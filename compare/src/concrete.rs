//! End-to-end construction with the real implementations.
//!
//! Every proof here is built by real code (twinpeaks' `Writer`,
//! `PeakProof::full_peak` and `slice_proof_with`, or the single-root
//! `Writer::prove`), encoded with [`crate::wire`], decoded again and verified
//! (`verify_proof`, `single_root::verify`). Sizes are encoded byte lengths.
//!
//! The structural model only plans: it decides what to adopt at each step
//! and which retained peaks cover a fragment. The real proof sizes are
//! checked against its predictions as they are built.

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use twinpeaks::{
    BlockSaltCursor, CoverIter, Digest, Domain, IdentityResolver, Peak, PeakProof, PublicKey,
    RootSeed, Seed, SequenceId, Signature, Writer, hash_leaf, peaks, slice_proof_with,
    verify_proof,
};

use crate::{
    alex::{Model, Policy},
    cost::{INDEX, SEED, SEQ_ID, SIG},
    interval::IntervalSet,
    rng::Rng,
    single_root, wire,
};

/// The commit digest of global commit `gid`.
pub fn digest(gid: u64) -> Digest {
    Digest(*blake3::hash(&gid.to_le_bytes()).as_bytes())
}

/// The commit to prove and the cut to make inside fragment `[s, e]`, shared
/// by every scheme: `(g, Some(c))` keeps `[s, c)` with `s < c <= e`.
pub fn picks(s: u64, e: u64) -> (u64, Option<u64>) {
    let mut rng = Rng::new(s.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ e);
    let len = e - s + 1;
    let g = s + rng.next_u64() % len;
    let c = (len >= 2).then(|| s + 1 + rng.next_u64() % (len - 1));
    (g, c)
}

/// Measured over every fragment of one run. Witness figures are weighted by
/// fragment length (a uniformly random commit or cut point).
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Measured {
    pub commits: u64,
    pub fragments: u64,
    /// Encoded bytes of every fragment's stored proofs.
    pub fragment_bytes: u64,
    pub fragment_proofs: u64,
    pub fragment_sigs: u64,
    /// What a full replica must persist per fragment: signatures and GGM
    /// openings (plus Alex's sequence and peak positions, which the DAG does
    /// not determine). Digests are rebuilt from the commits.
    pub persisted_bytes: u64,
    /// Fragments a separate holder rebuilt and verified from commit digests
    /// and the persisted material alone.
    pub rebuilt: u64,
    pub single_bytes: f64,
    pub single_max: u64,
    pub fork_bytes: f64,
    pub fork_max: u64,
    pub fork_exposed: f64,
    /// Every proof built, decoded and verified.
    pub verified: u64,
    /// Fragment proofs whose encoded size differs from the model's prediction.
    pub model_mismatches: u64,
    pub build: Duration,
    pub verify: Duration,
    weight: f64,
    fork_weight: f64,
}

impl Measured {
    fn witness(&mut self, len: u64, single: u64, fork: Option<(u64, u64)>) {
        let l = len as f64;
        self.weight += l;
        self.single_bytes += l * single as f64;
        self.single_max = self.single_max.max(single);
        if let Some((bytes, exposed)) = fork {
            self.fork_weight += l;
            self.fork_bytes += l * bytes as f64;
            self.fork_max = self.fork_max.max(bytes);
            self.fork_exposed += l * exposed as f64;
        }
    }

    /// Turn the weighted sums into means.
    pub fn finish(mut self) -> Self {
        self.single_bytes /= self.weight.max(1.0);
        self.fork_bytes /= self.fork_weight.max(1.0);
        self.fork_exposed /= self.fork_weight.max(1.0);
        self
    }
}

/// Combine runs: totals summed, witness means averaged, maxima kept.
pub fn mean(ms: &[Measured]) -> Measured {
    let c = ms.len() as f64;
    let sum_u = |f: &dyn Fn(&Measured) -> u64| ms.iter().map(f).sum::<u64>();
    let avg_f = |f: &dyn Fn(&Measured) -> f64| ms.iter().map(f).sum::<f64>() / c;
    Measured {
        commits: sum_u(&|m| m.commits),
        fragments: sum_u(&|m| m.fragments),
        fragment_bytes: sum_u(&|m| m.fragment_bytes),
        fragment_proofs: sum_u(&|m| m.fragment_proofs),
        fragment_sigs: sum_u(&|m| m.fragment_sigs),
        persisted_bytes: sum_u(&|m| m.persisted_bytes),
        rebuilt: sum_u(&|m| m.rebuilt),
        single_bytes: avg_f(&|m| m.single_bytes),
        single_max: ms.iter().map(|m| m.single_max).max().unwrap_or(0),
        fork_bytes: avg_f(&|m| m.fork_bytes),
        fork_max: ms.iter().map(|m| m.fork_max).max().unwrap_or(0),
        fork_exposed: avg_f(&|m| m.fork_exposed),
        verified: sum_u(&|m| m.verified),
        model_mismatches: sum_u(&|m| m.model_mismatches),
        build: ms.iter().map(|m| m.build).sum(),
        verify: ms.iter().map(|m| m.verify).sum(),
        ..Measured::default()
    }
}

#[derive(Default)]
struct SeqData {
    seq_id: Option<SequenceId>,
    leaves: Vec<Digest>,
    gids: Vec<u64>,
    /// Seed and signature of every peak this sequence signed.
    signed: HashMap<Peak, (Seed, Signature)>,
}

impl SeqData {
    fn full_peak(&self, author: PublicKey, p: Peak) -> PeakProof<Digest> {
        let (seed, sig) = self.signed[&p];
        let entries = self.leaves[p.start as usize..p.end_excl() as usize].to_vec();
        PeakProof::full_peak(
            author,
            self.seq_id.expect("sequence started"),
            p,
            seed,
            entries,
            sig,
        )
    }

    /// The leaf indices a proof reveals, with their commits.
    fn revealed(&self, p: &PeakProof<Digest>) -> Vec<(u64, u64)> {
        let mut out = Vec::new();
        let (mut pos, mut hidden) = (p.start, p.first_hidden);
        for &len in &p.run_lengths {
            if !hidden {
                out.extend((pos..pos + len).map(|i| (i, self.gids[i as usize])));
            }

            pos += len;
            hidden = !hidden;
        }

        out
    }

    /// Hidden leaves of `p` whose commit is at or after `cut`.
    fn hidden_at_or_after(&self, p: &PeakProof<Digest>, cut: u64) -> u64 {
        let (mut pos, mut hidden, mut n) = (p.start, p.first_hidden, 0);
        for &len in &p.run_lengths {
            if hidden {
                n += (pos..pos + len)
                    .filter(|&i| self.gids[i as usize] >= cut)
                    .count() as u64;
            }

            pos += len;
            hidden = !hidden;
        }

        n
    }
}

/// Encode, decode and verify; returns the encoded size.
fn check_peak(m: &mut Measured, author: PublicKey, p: &PeakProof<Digest>) -> u64 {
    let bytes = wire::encode_peak_proof(p);
    let t = Instant::now();
    let q = wire::decode_peak_proof(&bytes, author, p.entries.clone()).expect("decodes");
    verify_proof(&Domain::DEFAULT, &q, &IdentityResolver).expect("verifies");
    m.verify += t.elapsed();
    m.verified += 1;
    bytes.len() as u64
}

fn check_range(
    m: &mut Measured,
    w: &single_root::Writer,
    p: &single_root::RangeProof,
    a: u64,
    b: u64,
) -> u64 {
    let bytes = wire::encode_range_proof(p, b - a);
    let t = Instant::now();
    let (q, _) = wire::decode_range_proof(&bytes, w.lag()).expect("decodes");
    let ds: Vec<Digest> = (a..b).map(digest).collect();
    single_root::verify(&w.vk(), &w.doc(), w.lag(), &q, &ds).expect("verifies");
    m.verify += t.elapsed();
    m.verified += 1;
    bytes.len() as u64
}

/// Alex's design (or the one-log hybrid) end to end.
pub fn run_alex(policy: Policy, lengths: &[u64], ends: &[u64], rng: &mut Rng) -> Measured {
    let sk = SigningKey::from_bytes(&rng.bytes());
    let author = PublicKey(sk.verifying_key().to_bytes());
    let sign = |msg: &[u8; 32]| Signature(sk.sign(msg).to_bytes());
    let mut model = Model::new(policy);
    let mut seqs: Vec<SeqData> = Vec::new();
    let mut writer: Option<Writer> = None;
    let mut m = Measured::default();
    let (mut cursor, mut start) = (0usize, 0u64);

    for &len in lengths {
        model.new_session();
        if model.sequences().len() > seqs.len() {
            let w = Writer::new(Domain::DEFAULT, author, RootSeed::from_bytes(rng.bytes()));
            seqs.push(SeqData {
                seq_id: Some(w.sequence_id()),
                ..SeqData::default()
            });
            writer = Some(w);
        }

        for _ in 0..len {
            let adopted = model.commit();
            let gid = model.commits() - 1;
            let w = writer.as_mut().expect("session started");
            let seq = seqs.last_mut().expect("session started");
            let adopted_digests: Vec<Digest> = adopted.iter().map(|&g| digest(g)).collect();
            let n_before = seq.leaves.len() as u64;
            let out = w
                .step(&adopted_digests, digest(gid), sign)
                .expect("valid step");
            seq.leaves.extend(adopted_digests);
            seq.gids.extend(&adopted);
            seq.leaves.push(digest(gid));
            seq.gids.push(gid);

            let k = seq.leaves.len() as u64 - 1;
            let new: Vec<Peak> = peaks(k + 1)
                .as_slice()
                .iter()
                .copied()
                .filter(|p| p.end_excl() > n_before)
                .collect();
            let (own, extra) = new.split_last().expect("own peak");
            assert_eq!(extra.len(), out.extra.len());
            for (p, &pair) in extra.iter().zip(&out.extra) {
                seq.signed.insert(*p, pair);
            }

            seq.signed
                .insert(*own, (out.own_proof.seeds[0], out.own_proof.signature));

            if ends.get(cursor) != Some(&gid) {
                continue;
            }

            let target = IntervalSet::single(start, gid + 1);
            let in_target = |g: u64| (start..=gid).contains(&g);

            // The fragment's stored proofs (§7.5 / §8.2), non-redacting.
            let t = Instant::now();
            let plan = model.cover(&target, true, None);
            let stored: Vec<(usize, PeakProof<Digest>)> = plan
                .chosen
                .iter()
                .map(|&(si, p)| {
                    let s = &seqs[si];
                    let full = s.full_peak(author, p);
                    let keep = |i: u64| in_target(s.gids[i as usize]);
                    if (p.start..p.end_excl()).all(keep) {
                        (si, full)
                    } else {
                        let sliced = slice_proof_with(&full, |d: &Digest| *d, keep, false)
                            .expect("non-empty slice");
                        (si, sliced)
                    }
                })
                .collect();
            m.build += t.elapsed();

            let sizes: u64 = stored
                .iter()
                .map(|(_, p)| check_peak(&mut m, author, p))
                .sum();
            if sizes != plan.material.framed() {
                m.model_mismatches += 1;
            }

            m.fragments += 1;
            m.fragment_bytes += sizes;
            m.fragment_proofs += stored.len() as u64;
            m.fragment_sigs += stored.len() as u64;

            // Persisted minimum: per retained peak σ, peak seed, seq_id,
            // height and start. Rebuild each peak from the commits.
            let t = Instant::now();
            for &(si, p) in &plan.chosen {
                let full = seqs[si].full_peak(author, p);
                verify_proof(&Domain::DEFAULT, &full, &IdentityResolver)
                    .expect("peak rebuilt from commits and its seed verifies");
                m.persisted_bytes += SIG + SEED + SEQ_ID + 1 + INDEX;
            }

            m.verify += t.elapsed();
            m.rebuilt += 1;

            // Witnesses, cut from the stored proofs with redaction.
            let (g, cut) = picks(start, gid);
            let t = Instant::now();
            let (holder, idx) = stored
                .iter()
                .find_map(|(si, p)| {
                    seqs[*si]
                        .revealed(p)
                        .into_iter()
                        .find(|&(_, gg)| gg == g)
                        .map(|(i, _)| (p, i))
                })
                .expect("g is in the fragment");
            let one =
                slice_proof_with(holder, |d: &Digest| *d, |i| i == idx, true).expect("one leaf");
            // Fork from c - 1: everything before c is kept. The recipient has
            // the kept commits before this fragment, so each retained peak's
            // proof may reveal them (salt openings) instead of hiding them
            // (digests); keep whichever is smaller. Only cut commits are hidden.
            let fork: Option<Vec<(usize, PeakProof<Digest>)>> = cut.map(|c| {
                plan.chosen
                    .iter()
                    .filter_map(|&(si, p)| {
                        let s = &seqs[si];
                        let gid_of = |i: u64| s.gids[i as usize];
                        let in_frag = |i: u64| (start..c).contains(&gid_of(i));
                        (p.start..p.end_excl()).any(in_frag).then(|| {
                            let full = s.full_peak(author, p);
                            let narrow = slice_proof_with(&full, |d: &Digest| *d, in_frag, true)
                                .expect("non-empty");
                            let broad =
                                slice_proof_with(&full, |d: &Digest| *d, |i| gid_of(i) < c, true)
                                    .expect("non-empty");
                            let size = |q: &PeakProof<Digest>| wire::encode_peak_proof(q).len();
                            let best = if size(&broad) < size(&narrow) {
                                broad
                            } else {
                                narrow
                            };
                            (si, best)
                        })
                    })
                    .collect()
            });
            m.build += t.elapsed();

            let single = check_peak(&mut m, author, &one);
            let fork = fork.map(|ps| {
                let c = cut.expect("fork implies cut");
                let bytes = ps.iter().map(|(_, p)| check_peak(&mut m, author, p)).sum();
                let exposed = ps
                    .iter()
                    .map(|(si, p)| seqs[*si].hidden_at_or_after(p, c))
                    .sum();
                (bytes, exposed)
            });
            m.witness(gid + 1 - start, single, fork);
            start = gid + 1;
            cursor += 1;
        }
    }

    m.commits = model.commits();
    m
}

/// The cheapest start `a <= s` for proving the kept range `[a, c)` against
/// the σ at `n`: the recipient holds every commit before `c`, so the proof
/// may reveal from any top boundary before `s`, or from `s` itself.
pub fn cheapest_start(n: u64, s: u64, c: u64, lag: u64) -> u64 {
    single_root::tops_lag(n, lag)
        .iter()
        .map(|t| t.start)
        .filter(|&a| a <= s)
        .chain([s])
        .min_by_key(|&a| single_root::shape_lag(n, a, c, lag).framed())
        .expect("s is always a candidate")
}

/// The single-root variant end to end, with lag `lag`.
pub fn run_single_root(lag: u64, lengths: &[u64], ends: &[u64], rng: &mut Rng) -> Measured {
    let sk = SigningKey::from_bytes(&rng.bytes());
    let mut w = single_root::Writer::with_lag(sk, rng.bytes(), lag);
    let vk = VerifyingKey::from_bytes(&w.vk()).expect("valid key");
    // A separate holder that rebuilds the log from commits and openings only.
    let mut rebuilt = single_root::Log::default();
    let mut m = Measured::default();
    let (mut cursor, mut start) = (0usize, 0u64);
    let n: u64 = lengths.iter().sum();
    for gid in 0..n {
        w.append(digest(gid));
        if ends.get(cursor) != Some(&gid) {
            continue;
        }

        let e1 = gid + 1;
        let t = Instant::now();
        let stored = w.prove(e1, start, e1);
        m.build += t.elapsed();
        let size = check_range(&mut m, &w, &stored, start, e1);
        if size != single_root::shape_lag(e1, start, e1, lag).framed() {
            m.model_mismatches += 1;
        }

        m.fragments += 1;
        m.fragment_bytes += size;
        m.fragment_proofs += 1;
        m.fragment_sigs += 1;

        // Persisted minimum: the exact σ and the salt openings of [start, e1).
        // `n` is the author's commit count, which the DAG determines.
        let t = Instant::now();
        let openings: Vec<(Peak, Seed)> = CoverIter::new(start, e1 - start)
            .map(|b| (b, w.salt_seed(b)))
            .collect();
        let mut gid_next = start;
        for &(b, seed) in &openings {
            let mut salts = BlockSaltCursor::new(b, seed);
            while let Some(salt) = salts.next_salt() {
                rebuilt.push(hash_leaf(&digest(gid_next), &salt));
                gid_next += 1;
            }
        }

        let msg = single_root::message(&w.vk(), &w.doc(), e1, &rebuilt.root(e1, lag));
        let sig = ed25519_dalek::Signature::from_bytes(&w.signature_at(e1).0);
        vk.verify_strict(&msg, &sig)
            .expect("log rebuilt from commits and openings verifies");
        m.verify += t.elapsed();
        m.persisted_bytes += SIG + SEED * openings.len() as u64;
        m.rebuilt += 1;

        let (g, cut) = picks(start, gid);
        let t = Instant::now();
        let one = w.prove(e1, g, g + 1);
        let fork = cut.map(|c| {
            let a = cheapest_start(e1, start, c, lag);
            (w.prove(e1, a, c), a, c)
        });
        m.build += t.elapsed();
        let single = check_range(&mut m, &w, &one, g, g + 1);
        let fork = fork.map(|(p, a, c)| (check_range(&mut m, &w, &p, a, c), e1 - c));
        m.witness(e1 - start, single, fork);
        start = e1;
        cursor += 1;
    }

    m.commits = n;
    m
}

/// The cheapest valid proof of a fork's kept part `[s, c)` with the signatures
/// as of `n`: the recipient holds every commit before `c`, so each proof may
/// start at `s` or earlier (a top boundary, or 0). Returns the proofs' ranges
/// as `(anchor top or None for the bag, a, b)`.
pub fn fork_plan(
    scheme: crate::layouts::Scheme,
    n: u64,
    s: u64,
    c: u64,
) -> Vec<(Option<crate::index::Node>, u64, u64)> {
    use crate::{
        index::View,
        layouts::{Signing, proof_bytes},
    };
    let view = View::new(scheme.layout, n);
    match scheme.signing {
        Signing::Bag => {
            let a = view
                .tops()
                .iter()
                .map(|&t| view.range(t).0)
                .filter(|&a| a <= s)
                .chain([s])
                .min_by_key(|&a| proof_bytes(&view, view.root(), Signing::Bag, a, c))
                .expect("s is a candidate");
            vec![(None, a, c)]
        }

        Signing::PerTop => view
            .tops()
            .iter()
            .filter_map(|&t| {
                let (lo, hi) = view.range(t);
                let y = c.min(hi);
                (s.max(lo) < y).then(|| {
                    let x = [s.max(lo), lo]
                        .into_iter()
                        .min_by_key(|&x| proof_bytes(&view, t, Signing::PerTop, x, y))
                        .expect("two candidates");
                    (Some(t), x, y)
                })
            })
            .collect(),
    }
}

/// A single-log scheme over any index (generic engine) end to end.
pub fn run_layout(
    scheme: crate::layouts::Scheme,
    lengths: &[u64],
    ends: &[u64],
    rng: &mut Rng,
) -> Measured {
    use crate::{
        index::{Store, View},
        layouts::{self, Anchor, Proof, Signing, proof_bytes},
    };
    let sk = SigningKey::from_bytes(&rng.bytes());
    let mut w = layouts::Writer::new(scheme, sk, rng.bytes());
    let vk = VerifyingKey::from_bytes(&w.vk()).expect("valid key");
    let mut rebuilt = Store::new(scheme.layout);
    let mut m = Measured::default();
    let (mut cursor, mut start) = (0usize, 0u64);
    let n: u64 = lengths.iter().sum();

    let check = |m: &mut Measured, w: &layouts::Writer, p: &Proof| -> u64 {
        let bytes = p.encode();
        let t = Instant::now();
        let q = Proof::decode(&bytes, scheme).expect("decodes");
        let ds: Vec<Digest> = (q.start..q.start + q.len).map(digest).collect();
        layouts::verify(&w.vk(), &w.doc(), scheme, &q, &ds).expect("verifies");
        m.verify += t.elapsed();
        m.verified += 1;
        bytes.len() as u64
    };
    let prove =
        |w: &layouts::Writer, e1: u64, anchor: Option<crate::index::Node>, a: u64, b: u64| {
            match anchor {
                None => w.prove_bag(e1, a, b),
                Some(t) => w.prove_top(t, a, b),
            }
        };

    for gid in 0..n {
        w.append(digest(gid));
        if ends.get(cursor) != Some(&gid) {
            continue;
        }

        let e1 = gid + 1;
        let view = View::new(scheme.layout, e1);

        // Stored proofs: the bag at e1, or each top overlapping the fragment.
        let t = Instant::now();
        let stored: Vec<Proof> = match scheme.signing {
            Signing::Bag => vec![w.prove_bag(e1, start, e1)],
            Signing::PerTop => view
                .tops()
                .iter()
                .filter_map(|&top| {
                    let (lo, hi) = view.range(top);
                    let (x, y) = (start.max(lo), e1.min(hi));
                    (x < y).then(|| w.prove_top(top, x, y))
                })
                .collect(),
        };
        m.build += t.elapsed();
        let mut model = 0;
        let mut size = 0;
        for p in &stored {
            size += check(&mut m, &w, p);
            let node = match p.anchor {
                Anchor::Bag(_) => view.root(),
                Anchor::Top(t) => t,
            };
            model += proof_bytes(&view, node, scheme.signing, p.start, p.start + p.len);
        }

        if size != model {
            m.model_mismatches += 1;
        }

        m.fragments += 1;
        m.fragment_bytes += size;
        m.fragment_proofs += stored.len() as u64;
        m.fragment_sigs += stored.len() as u64;

        // Persisted minimum, rebuilt from commits and the fragment's openings.
        let t = Instant::now();
        let mut pos = start;
        for block in CoverIter::new(start, e1 - start) {
            let mut salts = BlockSaltCursor::new(block, w.salt_seed(block));
            while let Some(salt) = salts.next_salt() {
                rebuilt.push(hash_leaf(&digest(pos), &salt));
                pos += 1;
            }
        }

        match scheme.signing {
            Signing::Bag => {
                let msg =
                    single_root::message(&w.vk(), &w.doc(), e1, &rebuilt.hash(&view, view.root()));
                let sig = ed25519_dalek::Signature::from_bytes(&w.bag_signature(e1).0);
                vk.verify_strict(&msg, &sig).expect("rebuilt bag verifies");
            }

            Signing::PerTop => {
                for p in &stored {
                    let Anchor::Top(top) = p.anchor else {
                        unreachable!("per-top proofs")
                    };
                    let msg =
                        layouts::top_message(&w.vk(), &w.doc(), top, &rebuilt.hash(&view, top));
                    let sig = ed25519_dalek::Signature::from_bytes(&w.top_signature(top).0);
                    vk.verify_strict(&msg, &sig).expect("rebuilt top verifies");
                }
            }
        }

        m.verify += t.elapsed();
        m.persisted_bytes += layouts::persisted(scheme, start, gid).framed();
        m.rebuilt += 1;

        // Witnesses.
        let (g, cut) = picks(start, gid);
        let t = Instant::now();
        let one = match scheme.signing {
            Signing::Bag => w.prove_bag(e1, g, g + 1),
            Signing::PerTop => w.prove_top(view.top_of(g), g, g + 1),
        };
        let fork: Option<(Vec<Proof>, u64)> = cut.map(|c| {
            let plan = fork_plan(scheme, e1, start, c);
            let exposed = match scheme.signing {
                Signing::Bag => e1 - c,
                Signing::PerTop => plan
                    .iter()
                    .map(|&(t, _, _)| view.range(t.expect("per top")).1.saturating_sub(c))
                    .sum(),
            };
            (
                plan.into_iter()
                    .map(|(t, a, b)| prove(&w, e1, t, a, b))
                    .collect(),
                exposed,
            )
        });
        m.build += t.elapsed();
        let single = check(&mut m, &w, &one);
        let fork =
            fork.map(|(ps, exposed)| (ps.iter().map(|p| check(&mut m, &w, p)).sum(), exposed));
        m.witness(e1 - start, single, fork);
        start = e1;
        cursor += 1;
    }

    m.commits = n;
    m
}
