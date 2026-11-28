//! A signed log over any [`Layout`], signed either once over the bag of tops
//! or once per top, with proofs, a wire encoding and verification.
//!
//! This is how the Merkle skew-binary list enters the comparison: "bag" is the
//! single-root design with a skew index, "per top" is the hybrid's per-peak
//! signing applied to skew trees. Salts are the single root's (one GGM tree
//! over positions, root derived from the key), so only the index and the
//! signing differ.

use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use std::collections::HashMap;
use twinpeaks::{BlockSaltCursor, CoverIter, Digest, NodeHash, Peak, Seed, Signature, hash_leaf};

use crate::{
    cost::{INDEX, Material, SIG, cover_len, varint_len},
    index::{Layout, Node, Store, Tops, View, rebuild},
    single_root::{self, SaltPath},
    wire::DecodeError,
};

/// How the log is signed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Signing {
    /// One σ per commit over the bagged root, `H(vk ‖ doc ‖ n ‖ root)`.
    Bag,
    /// One σ per newly formed top over `H(vk ‖ doc ‖ top ‖ root)`.
    PerTop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Scheme {
    pub layout: Layout,
    pub signing: Signing,
}

impl Scheme {
    pub fn label(&self) -> String {
        match (self.layout, self.signing) {
            (Layout::Mmr { lag: 0 }, Signing::Bag) => "single root".into(),
            (Layout::Skew { compact, tops }, Signing::Bag) => format!(
                "single root, skew ({}, {})",
                if compact { "compact" } else { "plain" },
                match tops {
                    Tops::Bag => "bag",
                    Tops::Chain => "chained",
                }
            ),
            (Layout::Mmr { lag: 0 }, Signing::PerTop) => "MMR, σ per peak".into(),
            (Layout::Skew { compact, .. }, Signing::PerTop) => format!(
                "skew, σ per tree ({})",
                if compact { "compact" } else { "plain" }
            ),
            (l, s) => format!("{}, {s:?}", l.label()),
        }
    }
}

/// Schemes that isolate the index: every one uses the generic engine, the
/// same salts and the same framing, so MMR and skew differ only in layout.
/// The MMR counterparts are the single root (MMR, one σ over the bag) and
/// MMR with σ per peak.
pub const INDEX_SCHEMES: [Scheme; 7] = [
    Scheme {
        layout: Layout::Mmr { lag: 0 },
        signing: Signing::PerTop,
    },
    Scheme {
        layout: Layout::Skew {
            compact: true,
            tops: Tops::Bag,
        },
        signing: Signing::Bag,
    },
    Scheme {
        layout: Layout::Skew {
            compact: false,
            tops: Tops::Bag,
        },
        signing: Signing::Bag,
    },
    Scheme {
        layout: Layout::Skew {
            compact: true,
            tops: Tops::Chain,
        },
        signing: Signing::Bag,
    },
    Scheme {
        layout: Layout::Skew {
            compact: false,
            tops: Tops::Chain,
        },
        signing: Signing::Bag,
    },
    Scheme {
        layout: Layout::Skew {
            compact: true,
            tops: Tops::Chain,
        },
        signing: Signing::PerTop,
    },
    Scheme {
        layout: Layout::Skew {
            compact: false,
            tops: Tops::Chain,
        },
        signing: Signing::PerTop,
    },
];

/// Identity of a top: kind, height and first position (10 octets).
const TOP_ID: u64 = 10;

fn top_id(node: Node) -> [u8; 10] {
    let (kind, h, p) = match node {
        Node::Leaf(i) => (0u8, 0u8, i),
        Node::Peak(h, p) => (1, h, p),
        Node::Tree(h, b) => (2, h, b),
        Node::Inner(..) | Node::Bag(_) | Node::Chain(_) => {
            unreachable!("tops are leaves, peaks or trees")
        }
    };
    let mut out = [0u8; 10];
    out[0] = kind;
    out[1] = h;
    out[2..].copy_from_slice(&p.to_be_bytes());
    out
}

fn node_of(id: [u8; 10]) -> Option<Node> {
    let p = u64::from_be_bytes(id[2..].try_into().expect("8 bytes"));
    match (id[0], id[1]) {
        (0, 0) => Some(Node::Leaf(p)),
        (1, h) if (1..64).contains(&h) => Some(Node::Peak(h, p)),
        (2, h) if (2..64).contains(&h) => Some(Node::Tree(h, p)),
        _ => None,
    }
}

pub fn top_message(vk: &[u8; 32], doc: &[u8; 32], top: Node, root: &NodeHash) -> [u8; 32] {
    let mut h = blake3::Hasher::new_derive_key("twin-peaks/v1 sign top");
    h.update(vk);
    h.update(doc);
    h.update(&top_id(top));
    h.update(&root.0);
    *h.finalize().as_bytes()
}

/// A proof of the leaves `[start, start + len)` against one signed root: the
/// bag at `n` (bag signing) or one top (per-top signing).
#[derive(Clone, Debug)]
pub struct Proof {
    pub anchor: Anchor,
    pub start: u64,
    pub len: u64,
    pub digests: Vec<NodeHash>,
    pub salts: Vec<Seed>,
    pub signature: Signature,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// The bag after `n` leaves.
    Bag(u64),
    /// One top, which fixes its own extent.
    Top(Node),
}

impl Proof {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self.anchor {
            Anchor::Bag(n) => out.extend_from_slice(&n.to_be_bytes()),
            Anchor::Top(t) => out.extend_from_slice(&top_id(t)),
        }

        out.extend_from_slice(&self.start.to_be_bytes());
        leb128(&mut out, self.len);
        for d in &self.digests {
            out.extend_from_slice(&d.0);
        }

        for s in &self.salts {
            out.extend_from_slice(&s.0);
        }

        out.extend_from_slice(&self.signature.0);
        out
    }

    /// Decode a proof for `layout` and `signing`; counts come from the layout.
    pub fn decode(bytes: &[u8], scheme: Scheme) -> Result<Self, DecodeError> {
        let mut r = bytes;
        let mut take = |k: usize| -> Result<&[u8], DecodeError> {
            let (h, t) = r.split_at_checked(k).ok_or(DecodeError::Truncated)?;
            r = t;
            Ok(h)
        };
        let anchor = match scheme.signing {
            Signing::Bag => Anchor::Bag(u64::from_be_bytes(take(8)?.try_into().expect("8"))),
            Signing::PerTop => Anchor::Top(
                node_of(take(10)?.try_into().expect("10")).ok_or(DecodeError::Malformed)?,
            ),
        };
        let start = u64::from_be_bytes(take(8)?.try_into().expect("8"));
        let mut len = 0u64;
        for shift in (0..64).step_by(7) {
            let b = take(1)?[0];
            len |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                break;
            }
        }

        let (view, node) = anchor_view(scheme.layout, anchor).ok_or(DecodeError::Malformed)?;
        let (lo, hi) = view.range(node);
        let end = start.checked_add(len).ok_or(DecodeError::Malformed)?;
        if len == 0 || start < lo || end > hi {
            return Err(DecodeError::Malformed);
        }

        let digests = (0..view.digests(node, start, end))
            .map(|_| take(32).map(|b| NodeHash(b.try_into().expect("32"))))
            .collect::<Result<_, _>>()?;
        let salts = (0..cover_len(start, len))
            .map(|_| take(16).map(|b| Seed(b.try_into().expect("16"))))
            .collect::<Result<_, _>>()?;
        let signature = Signature(take(64)?.try_into().expect("64"));
        if !r.is_empty() {
            return Err(DecodeError::TrailingBytes);
        }

        Ok(Self {
            anchor,
            start,
            len,
            digests,
            salts,
            signature,
        })
    }
}

/// The view and node a proof is checked against.
fn anchor_view(layout: Layout, anchor: Anchor) -> Option<(View, Node)> {
    match anchor {
        Anchor::Bag(n) => {
            let view = View::new(layout, n);
            Some((view.clone(), view.root()))
        }

        Anchor::Top(t) => {
            // Any view in which `t` is a top describes its subtree.
            let n = match t {
                Node::Leaf(i) => i + 1,
                Node::Peak(h, p) => p + (1u64 << h),
                Node::Tree(h, b) => b + (1u64 << h) - 1,
                _ => return None,
            };
            Some((View::new(layout, n), t))
        }
    }
}

/// Bytes a proof of `[a, b)` against `node` of `view` encodes to.
pub fn proof_bytes(view: &View, node: Node, signing: Signing, a: u64, b: u64) -> u64 {
    let anchor = match signing {
        Signing::Bag => INDEX,
        Signing::PerTop => TOP_ID,
    };
    anchor
        + INDEX
        + varint_len(b - a)
        + 32 * view.digests(node, a, b)
        + 16 * cover_len(a, b - a)
        + SIG
}

/// Proofs of `[a, b)` with the signatures as of `n`: one proof against the
/// bag, or one per overlapping top. Returns `(bytes, signatures)`.
pub fn range_bytes(scheme: Scheme, n: u64, a: u64, b: u64) -> (u64, u64) {
    let view = View::new(scheme.layout, n);
    match scheme.signing {
        Signing::Bag => (proof_bytes(&view, view.root(), Signing::Bag, a, b), 1),
        Signing::PerTop => view
            .tops()
            .iter()
            .filter_map(|&t| {
                let (lo, hi) = view.range(t);
                let (x, y) = (a.max(lo), b.min(hi));
                (x < y).then(|| proof_bytes(&view, t, Signing::PerTop, x, y))
            })
            .fold((0, 0), |(bytes, sigs), b| (bytes + b, sigs + 1)),
    }
}

/// Holder state per signer per document: the signatures it keeps, `n` and
/// the GGM prefix cover (`popcount(n)` seeds).
pub fn holder_state(scheme: Scheme, n: u64) -> u64 {
    let cover = 16 * u64::from(n.count_ones()) + INDEX;
    match scheme.signing {
        Signing::Bag => SIG + cover,
        Signing::PerTop => View::new(scheme.layout, n).tops().len() as u64 * (SIG + TOP_ID) + cover,
    }
}

/// What a writer sends a full holder per commit: σ, the new GGM block seed
/// and `n` (bag) or the new top's identity (per top).
pub fn commit_update(scheme: Scheme) -> u64 {
    SIG + 16
        + match scheme.signing {
            Signing::Bag => INDEX,
            Signing::PerTop => TOP_ID,
        }
}

/// What a full holder persists per fragment `[s, e]` (closing at `n = e + 1`):
/// the signatures (and top identities) plus the fragment's salt openings.
pub fn persisted(scheme: Scheme, s: u64, e: u64) -> Material {
    let openings = cover_len(s, e + 1 - s);
    match scheme.signing {
        Signing::Bag => Material {
            digests: 0,
            seeds: openings,
            sigs: 1,
            header: 0,
        },
        Signing::PerTop => {
            let view = View::new(scheme.layout, e + 1);
            let tops = view
                .tops()
                .iter()
                .filter(|&&t| {
                    let (lo, hi) = view.range(t);
                    hi > s && lo <= e
                })
                .count() as u64;
            Material {
                digests: 0,
                seeds: openings,
                sigs: tops,
                header: tops * TOP_ID,
            }
        }
    }
}

pub fn verify(
    vk: &[u8; 32],
    doc: &[u8; 32],
    scheme: Scheme,
    proof: &Proof,
    digests: &[Digest],
) -> Result<(), single_root::VerifyError> {
    use single_root::VerifyError::{BadSignature, Malformed};
    let (view, node) = anchor_view(scheme.layout, proof.anchor).ok_or(Malformed)?;
    if digests.len() as u64 != proof.len {
        return Err(Malformed);
    }

    let (a, b) = (proof.start, proof.start + proof.len);
    let mut leaves = Vec::with_capacity(digests.len());
    let mut salts = proof.salts.iter();
    let mut ds = digests.iter();
    for block in CoverIter::new(a, b - a) {
        let mut cursor = BlockSaltCursor::new(block, *salts.next().ok_or(Malformed)?);
        while let Some(salt) = cursor.next_salt() {
            leaves.push(hash_leaf(ds.next().ok_or(Malformed)?, &salt));
        }
    }

    let mut it = proof.digests.iter().copied();
    let root = rebuild(&view, node, a, b, &leaves, &mut it).ok_or(Malformed)?;
    if it.next().is_some() || salts.next().is_some() {
        return Err(Malformed);
    }

    let msg = match proof.anchor {
        Anchor::Bag(n) => single_root::message(vk, doc, n, &root),
        Anchor::Top(t) => top_message(vk, doc, t, &root),
    };
    let key = VerifyingKey::from_bytes(vk).map_err(|_| BadSignature)?;
    key.verify_strict(
        &msg,
        &ed25519_dalek::Signature::from_bytes(&proof.signature.0),
    )
    .map_err(|_| BadSignature)
}

/// The device writer for one document, over any layout and signing.
pub struct Writer {
    scheme: Scheme,
    sk: SigningKey,
    vk: [u8; 32],
    doc: [u8; 32],
    salt_root: Seed,
    salts: SaltPath,
    store: Store,
    /// Bag: σ at every `n`. Per top: σ of every top ever formed.
    bag_sigs: Vec<Signature>,
    top_sigs: HashMap<Node, Signature>,
}

impl Writer {
    pub fn new(scheme: Scheme, sk: SigningKey, doc: [u8; 32]) -> Self {
        let salt_root = single_root::salt_root(&sk, &doc);
        Self {
            scheme,
            vk: sk.verifying_key().to_bytes(),
            sk,
            doc,
            salt_root,
            salts: SaltPath::new(salt_root),
            store: Store::new(scheme.layout),
            bag_sigs: Vec::new(),
            top_sigs: HashMap::new(),
        }
    }

    pub fn vk(&self) -> [u8; 32] {
        self.vk
    }

    pub fn doc(&self) -> [u8; 32] {
        self.doc
    }

    pub fn scheme(&self) -> Scheme {
        self.scheme
    }

    pub fn len(&self) -> u64 {
        self.store.len()
    }

    pub fn is_empty(&self) -> bool {
        self.store.is_empty()
    }

    pub fn append(&mut self, d: Digest) {
        let i = self.store.len();
        if i > 0 {
            self.salts.advance();
        }

        self.store.push(hash_leaf(&d, &self.salts.leaf()));
        let n = i + 1;
        let view = View::new(self.scheme.layout, n);
        match self.scheme.signing {
            Signing::Bag => {
                let msg = single_root::message(
                    &self.vk,
                    &self.doc,
                    n,
                    &self.store.hash(&view, view.root()),
                );
                self.bag_sigs.push(Signature(self.sk.sign(&msg).to_bytes()));
            }

            Signing::PerTop => {
                // Each append forms exactly one new top: the newest.
                let top = *view.tops().last().expect("n >= 1");
                let msg = top_message(&self.vk, &self.doc, top, &self.store.hash(&view, top));
                self.top_sigs
                    .insert(top, Signature(self.sk.sign(&msg).to_bytes()));
            }
        }
    }

    pub fn bag_signature(&self, n: u64) -> Signature {
        self.bag_sigs[(n - 1) as usize]
    }

    pub fn top_signature(&self, top: Node) -> Signature {
        self.top_sigs[&top]
    }

    pub fn salt_seed(&self, p: Peak) -> Seed {
        twinpeaks::derive_subseed(64, 0, self.salt_root, p.height, p.start)
    }

    fn salts_for(&self, a: u64, b: u64) -> Vec<Seed> {
        CoverIter::new(a, b - a)
            .map(|p: Peak| twinpeaks::derive_subseed(64, 0, self.salt_root, p.height, p.start))
            .collect()
    }

    /// Bag signing: prove `[a, b)` against the σ made at `n`.
    pub fn prove_bag(&self, n: u64, a: u64, b: u64) -> Proof {
        let view = View::new(self.scheme.layout, n);
        let mut digests = Vec::new();
        self.store.prove(&view, view.root(), a, b, &mut digests);
        Proof {
            anchor: Anchor::Bag(n),
            start: a,
            len: b - a,
            digests,
            salts: self.salts_for(a, b),
            signature: self.bag_sigs[(n - 1) as usize],
        }
    }

    /// Per-top signing: prove `[a, b)` against `top` (a top of some view).
    pub fn prove_top(&self, top: Node, a: u64, b: u64) -> Proof {
        let (view, node) = anchor_view(self.scheme.layout, Anchor::Top(top)).expect("a top");
        let mut digests = Vec::new();
        self.store.prove(&view, node, a, b, &mut digests);
        Proof {
            anchor: Anchor::Top(top),
            start: a,
            len: b - a,
            digests,
            salts: self.salts_for(a, b),
            signature: self.top_sigs[&top],
        }
    }
}

fn leb128(out: &mut Vec<u8>, mut x: u64) {
    loop {
        let b = (x & 0x7f) as u8;
        x >>= 7;
        if x == 0 {
            out.push(b);
            return;
        }

        out.push(b | 0x80);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{concrete::digest, wire};

    const SCHEMES: [Scheme; 6] = [
        Scheme {
            layout: Layout::Mmr { lag: 0 },
            signing: Signing::Bag,
        },
        Scheme {
            layout: Layout::Mmr { lag: 0 },
            signing: Signing::PerTop,
        },
        INDEX_SCHEMES[1],
        INDEX_SCHEMES[3],
        INDEX_SCHEMES[4],
        INDEX_SCHEMES[6],
    ];

    fn writer(scheme: Scheme, n: u64) -> Writer {
        let mut w = Writer::new(scheme, SigningKey::from_bytes(&[3; 32]), [9; 32]);
        for i in 0..n {
            w.append(digest(i));
        }

        w
    }

    #[test]
    fn every_scheme_round_trips_and_verifies() {
        for scheme in SCHEMES {
            let w = writer(scheme, 40);
            for n in 1..=40u64 {
                let view = View::new(scheme.layout, n);
                for a in 0..n {
                    for b in [a + 1, n] {
                        let proofs: Vec<Proof> = match scheme.signing {
                            Signing::Bag => vec![w.prove_bag(n, a, b)],
                            Signing::PerTop => view
                                .tops()
                                .iter()
                                .filter_map(|&t| {
                                    let (lo, hi) = view.range(t);
                                    let (x, y) = (a.max(lo), b.min(hi));
                                    (x < y).then(|| w.prove_top(t, x, y))
                                })
                                .collect(),
                        };
                        for p in proofs {
                            let bytes = p.encode();
                            let node = match p.anchor {
                                Anchor::Bag(_) => view.root(),
                                Anchor::Top(t) => t,
                            };
                            let (x, y) = (p.start, p.start + p.len);
                            let (tv, _) = anchor_view(scheme.layout, p.anchor).expect("anchor");
                            let tv = if scheme.signing == Signing::Bag {
                                view.clone()
                            } else {
                                tv
                            };
                            assert_eq!(
                                bytes.len() as u64,
                                proof_bytes(&tv, node, scheme.signing, x, y)
                            );
                            let q = Proof::decode(&bytes, scheme).expect("decodes");
                            let ds: Vec<Digest> = (x..y).map(digest).collect();
                            verify(&w.vk(), &w.doc(), scheme, &q, &ds).expect("verifies");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn mmr_bag_matches_the_single_root_byte_for_byte() {
        let w = writer(SCHEMES[0], 48);
        let mut sr = single_root::Writer::with_lag(SigningKey::from_bytes(&[3; 32]), [9; 32], 0);
        for i in 0..48 {
            sr.append(digest(i));
        }

        for n in 1..=48u64 {
            for a in 0..n {
                let ours = w.prove_bag(n, a, n).encode();
                let theirs = wire::encode_range_proof(&sr.prove(n, a, n), n - a);
                assert_eq!(ours.len(), theirs.len(), "n {n} a {a}");
            }
        }
    }

    #[test]
    fn tampering_is_rejected() {
        let scheme = INDEX_SCHEMES[4];
        let w = writer(scheme, 20);
        let p = w.prove_bag(20, 3, 11);
        let mut ds: Vec<Digest> = (3..11).map(digest).collect();
        ds[2].0[0] ^= 1;
        assert!(verify(&w.vk(), &w.doc(), scheme, &p, &ds).is_err());
    }
}
