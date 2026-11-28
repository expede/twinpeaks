//! The single-root variant from the twin-peaks-tweaks spike (its latest
//! decisions: one deterministic GGM root, one σ per author per fragment).
//!
//! - One append-only log per (signer, document), spanning sessions.
//! - Leaf `ℓ_i = H_leaf(d_i ‖ salt_i)`. Salts come from one GGM tree over
//!   2^64 positions whose root seed is `KDF(sk, "salt-root", doc)`, so no salt
//!   secret is persisted and leaves never change (no re-salting).
//! - Index: an MMR whose peaks (the _tops_) are bagged oldest first:
//!   `B_1 = H(T_0, T_1)`, `B_j = H(B_{j-1}, T_j)`. The spike proposed a lag of
//!   2 (the newest two leaves kept out of the MMR as singleton tops, to make
//!   proofs of the newest commits cheap). Measured against fragment-anchored
//!   witnesses, lag 0 is smaller in every case, so it is the default
//!   ([`LAG`]); the lag stays a parameter for comparison.
//! - One Ed25519 signature per commit over `H(vk ‖ doc ‖ n ‖ root)`. It covers
//!   the whole log, so holders keep only the latest.
//! - A holder's salt state is the prefix cover of `[0, n)`: `popcount(n)` seeds.
//!   Each commit sends σ plus one seed, the seed of the block that `n` closes.
//!
//! The hash, node, GGM and cover primitives are twinpeaks' own, so CPU
//! comparisons measure the layout, not the primitives.

use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use twinpeaks::{
    BlockSaltCursor, CoverIter, Digest, MerkleStack, NodeHash, Peak, Seed, Signature,
    derive_subseed, ggm_left, ggm_right, hash_leaf, hash_node, peaks,
};

use crate::cost::{INDEX, Material, cover_len};

/// Newest leaves kept out of the MMR as singleton tops. With 0, the tops are
/// exactly the MMR peaks (the same peaks twinpeaks signs one by one).
pub const LAG: u64 = 0;

const SIGN_CONTEXT: &str = "twin-peaks/v1 sign";
const SALT_ROOT_CONTEXT: &str = "twin-peaks/v1 salt-root";

/// The tops of the bag after `n` leaves, oldest first.
pub fn tops(n: u64) -> Vec<Peak> {
    tops_lag(n, LAG)
}

/// [`tops`] with the newest `lag` leaves kept out of the MMR.
pub fn tops_lag(n: u64, lag: u64) -> Vec<Peak> {
    let a = n.saturating_sub(lag);
    let mut out: Vec<Peak> = peaks(a).as_slice().to_vec();
    out.extend((a..n).map(|i| Peak {
        height: 0,
        start: i,
    }));
    out
}

/// Material needed to prove the leaf range `[a, b)` against the root after
/// `n` leaves: digests, salt seeds and one signature. `framed` adds `n`, `a`
/// and the range length.
pub fn shape(n: u64, a: u64, b: u64) -> Material {
    shape_lag(n, a, b, LAG)
}

/// [`shape`] for a log with lag `lag`.
pub fn shape_lag(n: u64, a: u64, b: u64, lag: u64) -> Material {
    assert!(a < b && b <= n, "range [{a}, {b}) outside [0, {n})");
    let tops = tops_lag(n, lag);
    let j0 = tops.iter().position(|t| t.end_excl() > a).expect("a < n");
    let j1 = tops.iter().rposition(|t| t.start < b).expect("b > 0");

    let left = u64::from(j0 > 0);
    let inner: u64 = tops[j0..=j1]
        .iter()
        .map(|t| {
            let (lo, hi) = (a.max(t.start), b.min(t.end_excl()));
            cover_len(t.start, lo - t.start) + cover_len(hi, t.end_excl() - hi)
        })
        .sum();
    let right = (tops.len() - 1 - j1) as u64;

    Material {
        digests: left + inner + right,
        seeds: cover_len(a, b - a),
        sigs: 1,
        header: 2 * INDEX + crate::cost::varint_len(b - a),
    }
}

/// Holder state per signer per document: σ, `n` and the prefix salt cover.
pub fn holder_state(n: u64) -> Material {
    Material {
        digests: 0,
        seeds: u64::from(n.count_ones()),
        sigs: 1,
        header: INDEX,
    }
}

/// What a writer sends a full holder per commit: σ, `n` and one seed.
pub fn commit_update() -> Material {
    Material {
        digests: 0,
        seeds: 1,
        sigs: 1,
        header: INDEX,
    }
}

/// Merkle nodes for every complete subtree appended so far.
#[derive(Clone, Debug, Default)]
pub struct Log {
    /// `levels[h][i]` is the subtree hash of `Peak { height: h, start: i << h }`.
    levels: Vec<Vec<NodeHash>>,
}

impl Log {
    pub fn len(&self) -> u64 {
        self.levels.first().map_or(0, |l| l.len() as u64)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn push(&mut self, leaf: NodeHash) {
        let mut h = 0;
        let mut node = leaf;
        loop {
            if self.levels.len() == h {
                self.levels.push(Vec::new());
            }

            self.levels[h].push(node);
            let idx = self.levels[h].len();
            if idx % 2 == 1 {
                break;
            }

            node = hash_node(&self.levels[h][idx - 2], &self.levels[h][idx - 1]);
            h += 1;
        }
    }

    pub fn node(&self, p: Peak) -> NodeHash {
        self.levels[p.height as usize][(p.start >> p.height) as usize]
    }

    /// The bagged root after the first `n` leaves (any `n <= len`).
    pub fn root(&self, n: u64, lag: u64) -> NodeHash {
        fold(tops_lag(n, lag).into_iter().map(|t| self.node(t)))
    }

    /// The digests of [`RangeProof`] for `[a, b)` against `root(n)`.
    pub fn prove(&self, n: u64, a: u64, b: u64, lag: u64) -> (Option<NodeHash>, Vec<NodeHash>) {
        let tops = tops_lag(n, lag);
        let j0 = tops.iter().position(|t| t.end_excl() > a).expect("a < n");
        let j1 = tops.iter().rposition(|t| t.start < b).expect("b > 0");
        let left = (j0 > 0).then(|| fold(tops[..j0].iter().map(|&t| self.node(t))));
        let mut hashes = Vec::new();
        for t in &tops[j0..=j1] {
            let (lo, hi) = (a.max(t.start), b.min(t.end_excl()));
            hashes.extend(CoverIter::new(t.start, lo - t.start).map(|p| self.node(p)));
            hashes.extend(CoverIter::new(hi, t.end_excl() - hi).map(|p| self.node(p)));
        }

        hashes.extend(tops[j1 + 1..].iter().map(|&t| self.node(t)));
        (left, hashes)
    }
}

/// Oldest-first left fold of the tops.
fn fold(mut tops: impl Iterator<Item = NodeHash>) -> NodeHash {
    let first = tops.next().expect("at least one top");
    tops.fold(first, |acc, t| hash_node(&acc, &t))
}

/// The signed message `H(vk ‖ doc ‖ n ‖ root)`.
pub fn message(vk: &[u8; 32], doc: &[u8; 32], n: u64, root: &NodeHash) -> [u8; 32] {
    let mut h = blake3::Hasher::new_derive_key(SIGN_CONTEXT);
    h.update(vk);
    h.update(doc);
    h.update(&n.to_be_bytes());
    h.update(&root.0);
    *h.finalize().as_bytes()
}

/// GGM seeds along the path to the current leaf, so each append costs about
/// two seed derivations (as in twinpeaks' writer frontier).
#[derive(Clone, Debug)]
pub(crate) struct SaltPath {
    /// `path[h]` is the seed of the height-`h` block containing `pos`.
    path: [Seed; 65],
    pos: u64,
}

impl SaltPath {
    pub(crate) fn new(root: Seed) -> Self {
        let mut path = [Seed([0; 16]); 65];
        path[64] = root;
        let mut s = Self { path, pos: 0 };
        s.descend(63);
        s
    }

    /// Recompute `path[top..=0]` for `self.pos` from `path[top + 1]`.
    fn descend(&mut self, top: u8) {
        for h in (0..=top).rev() {
            let child_p = (self.pos >> h) << h;
            let parent = self.path[h as usize + 1];
            self.path[h as usize] = if (self.pos >> h) & 1 == 0 {
                ggm_left(&parent, h, child_p)
            } else {
                ggm_right(&parent, h, child_p)
            };
        }
    }

    /// The salt of the current leaf.
    pub(crate) fn leaf(&self) -> Seed {
        self.path[0]
    }

    pub(crate) fn advance(&mut self) {
        self.pos += 1;
        self.descend(self.pos.trailing_zeros() as u8);
    }
}

/// The GGM root of a (signer, document) log: `KDF(sk, "salt-root", doc)`.
pub fn salt_root(sk: &SigningKey, doc: &[u8; 32]) -> Seed {
    let mut kdf = blake3::Hasher::new_derive_key(SALT_ROOT_CONTEXT);
    kdf.update(sk.as_bytes());
    kdf.update(doc);
    let mut root = [0u8; 16];
    root.copy_from_slice(&kdf.finalize().as_bytes()[..16]);
    Seed(root)
}

/// What a writer emits per commit.
#[derive(Clone, Debug)]
pub struct CommitOutput {
    pub n: u64,
    pub signature: Signature,
    /// Seed of the block `Peak { height: ctz(n), start: n - 2^ctz(n) }`.
    pub block_seed: Seed,
}

/// The device writer for one document.
pub struct Writer {
    sk: SigningKey,
    vk: [u8; 32],
    doc: [u8; 32],
    salt_root: Seed,
    salts: SaltPath,
    log: Log,
    lag: u64,
    /// Every σ so far, for building proofs against older roots (benches and
    /// fragments). A real writer keeps only the latest.
    sigs: Vec<Signature>,
}

impl Writer {
    /// A writer with the default lag ([`LAG`]).
    pub fn new(sk: SigningKey, doc: [u8; 32]) -> Self {
        Self::with_lag(sk, doc, LAG)
    }

    pub fn with_lag(sk: SigningKey, doc: [u8; 32], lag: u64) -> Self {
        let salt_root = salt_root(&sk, &doc);
        Self {
            vk: sk.verifying_key().to_bytes(),
            sk,
            doc,
            salt_root,
            salts: SaltPath::new(salt_root),
            log: Log::default(),
            lag,
            sigs: Vec::new(),
        }
    }

    pub fn vk(&self) -> [u8; 32] {
        self.vk
    }

    pub fn doc(&self) -> [u8; 32] {
        self.doc
    }

    pub fn lag(&self) -> u64 {
        self.lag
    }

    pub fn log(&self) -> &Log {
        &self.log
    }

    pub fn signature_at(&self, n: u64) -> Signature {
        self.sigs[(n - 1) as usize]
    }

    pub fn salt_seed(&self, p: Peak) -> Seed {
        derive_subseed(64, 0, self.salt_root, p.height, p.start)
    }

    pub fn append(&mut self, d: Digest) -> CommitOutput {
        let i = self.log.len();
        if i > 0 {
            self.salts.advance();
        }

        let salt = self.salts.path[0];
        self.log.push(hash_leaf(&d, &salt));
        let n = i + 1;
        let msg = message(&self.vk, &self.doc, n, &self.log.root(n, self.lag));
        let signature = Signature(self.sk.sign(&msg).to_bytes());
        self.sigs.push(signature);
        CommitOutput {
            n,
            signature,
            block_seed: self.salts.path[n.trailing_zeros() as usize],
        }
    }

    /// A proof of `[a, b)` against the σ the writer made at `n`.
    pub fn prove(&self, n: u64, a: u64, b: u64) -> RangeProof {
        let (left, hashes) = self.log.prove(n, a, b, self.lag);
        RangeProof {
            n,
            start: a,
            left,
            hashes,
            salts: CoverIter::new(a, b - a)
                .map(|p| self.salt_seed(p))
                .collect(),
            signature: self.signature_at(n),
        }
    }
}

/// A proof that the leaves `[start, start + len)` are in the log signed at `n`.
#[derive(Clone, Debug)]
pub struct RangeProof {
    pub n: u64,
    pub start: u64,
    /// Fold of the tops before the range, if any.
    pub left: Option<NodeHash>,
    /// Hidden covers inside each touched top (left part, then right part),
    /// then every later top.
    pub hashes: Vec<NodeHash>,
    /// One seed per block of `cover(start, len)`.
    pub salts: Vec<Seed>,
    pub signature: Signature,
}

impl RangeProof {
    pub fn material(&self, len: u64) -> Material {
        Material {
            digests: u64::from(self.left.is_some()) + self.hashes.len() as u64,
            seeds: self.salts.len() as u64,
            sigs: 1,
            header: 2 * INDEX + crate::cost::varint_len(len),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum VerifyError {
    Malformed,
    BadSignature,
}

/// Stateless verification of `digests` at `[proof.start, ..)` for a log with
/// lag `lag` (a protocol constant, not carried in the proof).
pub fn verify(
    vk: &[u8; 32],
    doc: &[u8; 32],
    lag: u64,
    proof: &RangeProof,
    digests: &[Digest],
) -> Result<(), VerifyError> {
    let (n, a) = (proof.n, proof.start);
    let b = a
        .checked_add(digests.len() as u64)
        .filter(|&b| a < b && b <= n)
        .ok_or(VerifyError::Malformed)?;

    let mut leaves = Vec::with_capacity(digests.len());
    let mut salts = proof.salts.iter();
    let mut ds = digests.iter();
    for block in CoverIter::new(a, b - a) {
        let seed = *salts.next().ok_or(VerifyError::Malformed)?;
        let mut cursor = BlockSaltCursor::new(block, seed);
        while let Some(salt) = cursor.next_salt() {
            let d = ds.next().ok_or(VerifyError::Malformed)?;
            leaves.push(hash_leaf(d, &salt));
        }
    }

    if salts.next().is_some() {
        return Err(VerifyError::Malformed);
    }

    let tops = tops_lag(n, lag);
    let j0 = tops
        .iter()
        .position(|t| t.end_excl() > a)
        .ok_or(VerifyError::Malformed)?;
    let j1 = tops
        .iter()
        .rposition(|t| t.start < b)
        .ok_or(VerifyError::Malformed)?;
    let mut hashes = proof.hashes.iter();
    let mut next = || hashes.next().copied().ok_or(VerifyError::Malformed);
    let mut acc = match (j0 > 0, proof.left) {
        (true, Some(l)) => Some(l),
        (false, None) => None,
        _ => return Err(VerifyError::Malformed),
    };

    let mut leaf_iter = leaves.into_iter();
    for t in &tops[j0..=j1] {
        let (lo, hi) = (a.max(t.start), b.min(t.end_excl()));
        let mut stack = MerkleStack::new();
        let push = |stack: &mut MerkleStack, h: u8, x: NodeHash| {
            stack
                .push_and_merge(h, x)
                .map_err(|_| VerifyError::Malformed)
        };
        for p in CoverIter::new(t.start, lo - t.start) {
            push(&mut stack, p.height, next()?)?;
        }

        for _ in lo..hi {
            push(
                &mut stack,
                0,
                leaf_iter.next().ok_or(VerifyError::Malformed)?,
            )?;
        }

        for p in CoverIter::new(hi, t.end_excl() - hi) {
            push(&mut stack, p.height, next()?)?;
        }

        let top = stack.finish(t.height).ok_or(VerifyError::Malformed)?;
        acc = Some(acc.map_or(top, |l| hash_node(&l, &top)));
    }

    let mut root = acc.expect("j0..=j1 is non-empty");
    for _ in j1 + 1..tops.len() {
        root = hash_node(&root, &next()?);
    }

    if hashes.next().is_some() {
        return Err(VerifyError::Malformed);
    }

    let key = VerifyingKey::from_bytes(vk).map_err(|_| VerifyError::BadSignature)?;
    let sig = ed25519_dalek::Signature::from_bytes(&proof.signature.0);
    key.verify_strict(&message(vk, doc, n, &root), &sig)
        .map_err(|_| VerifyError::BadSignature)
}

/// A full holder: has every commit, keeps σ, `n` and the prefix salt cover.
#[derive(Clone)]
pub struct Holder {
    vk: [u8; 32],
    doc: [u8; 32],
    log: Log,
    lag: u64,
    /// Seeds of `cover(0, n)`, tallest first.
    cover: Vec<(Peak, Seed)>,
    signature: Option<Signature>,
}

impl Holder {
    pub fn new(vk: [u8; 32], doc: [u8; 32], lag: u64) -> Self {
        Self {
            vk,
            doc,
            log: Log::default(),
            lag,
            cover: Vec::new(),
            signature: None,
        }
    }

    pub fn state(&self) -> Material {
        holder_state(self.log.len())
    }

    /// Admit the next commit with the writer's update. Checks that the new
    /// block seed derives every seed it replaces and the new σ.
    pub fn admit(&mut self, d: Digest, update: &CommitOutput) -> Result<(), VerifyError> {
        let i = self.log.len();
        let n = i + 1;
        if update.n != n {
            return Err(VerifyError::Malformed);
        }

        let h = n.trailing_zeros() as u8;
        let block = Peak {
            height: h,
            start: n - (1u64 << h),
        };
        let merged = self.cover.len().saturating_sub(h as usize);
        for &(p, s) in &self.cover[merged..] {
            if derive_subseed(
                block.height,
                block.start,
                update.block_seed,
                p.height,
                p.start,
            ) != s
            {
                return Err(VerifyError::Malformed);
            }
        }

        let salt = derive_subseed(block.height, block.start, update.block_seed, 0, i);
        self.log.push(hash_leaf(&d, &salt));
        let msg = message(&self.vk, &self.doc, n, &self.log.root(n, self.lag));
        let key = VerifyingKey::from_bytes(&self.vk).map_err(|_| VerifyError::BadSignature)?;
        key.verify_strict(
            &msg,
            &ed25519_dalek::Signature::from_bytes(&update.signature.0),
        )
        .map_err(|_| VerifyError::BadSignature)?;
        self.cover.truncate(merged);
        self.cover.push((block, update.block_seed));
        self.signature = Some(update.signature);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(i: u64) -> Digest {
        Digest(*blake3::hash(&i.to_le_bytes()).as_bytes())
    }

    fn writer(n: u64) -> (Writer, Vec<Digest>) {
        let mut w = Writer::new(SigningKey::from_bytes(&[3; 32]), [9; 32]);
        let ds: Vec<Digest> = (0..n).map(digest).collect();
        for &d in &ds {
            w.append(d);
        }

        (w, ds)
    }

    #[test]
    fn salt_path_matches_derive_subseed() {
        let (w, _) = writer(1);
        let mut path = SaltPath::new(w.salt_root);
        for i in 0..300u64 {
            assert_eq!(
                path.path[0],
                w.salt_seed(Peak {
                    height: 0,
                    start: i
                }),
                "leaf {i}"
            );
            path.advance();
        }
    }

    #[test]
    fn every_range_verifies_and_matches_shape() {
        let (w, ds) = writer(40);
        for n in 1..=40u64 {
            for a in 0..n {
                for b in a + 1..=n {
                    let proof = w.prove(n, a, b);
                    let digests = &ds[a as usize..b as usize];
                    assert_eq!(
                        verify(&w.vk, &w.doc, w.lag, &proof, digests),
                        Ok(()),
                        "n={n} [{a},{b})"
                    );
                    assert_eq!(proof.material(b - a), shape(n, a, b), "n={n} [{a},{b})");
                }
            }
        }
    }

    #[test]
    fn tampering_is_rejected() {
        let (w, mut ds) = writer(13);
        let proof = w.prove(13, 4, 9);
        ds[5].0[0] ^= 1;
        assert_eq!(
            verify(&w.vk, &w.doc, w.lag, &proof, &ds[4..9]),
            Err(VerifyError::BadSignature)
        );
    }

    #[test]
    fn lag_two_makes_the_newest_two_cost_one_and_two_digests() {
        for n in 3..2000u64 {
            assert_eq!(shape_lag(n, n - 1, n, 2).digests, 1, "n={n}");
            assert_eq!(shape_lag(n, n - 2, n - 1, 2).digests, 2, "n={n}");
        }
    }

    #[test]
    fn lag_zero_tops_are_the_mmr_peaks() {
        for n in 1..2000u64 {
            assert_eq!(tops(n), peaks(n).as_slice().to_vec(), "n={n}");
        }
    }

    #[test]
    fn holder_tracks_writer() {
        let mut w = Writer::new(SigningKey::from_bytes(&[5; 32]), [1; 32]);
        let mut h = Holder::new(w.vk(), w.doc(), w.lag());
        for i in 0..257 {
            let d = digest(i);
            let out = w.append(d);
            h.admit(d, &out).expect("honest update");
            assert_eq!(h.cover.len() as u32, (i + 1).count_ones());
        }

        let mut bad = w.append(digest(999));
        bad.block_seed.0[0] ^= 1;
        assert_eq!(h.admit(digest(999), &bad), Err(VerifyError::Malformed));
    }
}
