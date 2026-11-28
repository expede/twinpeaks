//! Structural model of twinpeaks (Alex's design on main) across sessions.
//!
//! Each session (process lifetime) is a new writer with a fresh `K_root`, so a
//! new sequence (spec §6.3–6.4). The history is linear and sessions run one
//! after another, so every earlier commit is a causal ancestor of every later
//! one. A sequence is stored as runs of global commit IDs (`gid`): its own
//! commits, and the commits it adopted.
//!
//! Costs follow the spec's `PeakProof` layout (§4.1) exactly. The tests check
//! them against the `twinpeaks` crate's own writer and slicer.

use std::collections::{BTreeMap, HashMap};

use twinpeaks::{Peak, peaks};

use crate::{
    cost::{INDEX, Material, SEQ_ID, cover_len, varint_len},
    interval::IntervalSet,
};

/// Adoption policy (spec §6.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Policy {
    /// Never adopt: one sequence per session, nothing ever merges.
    None,
    /// The spec's tiered policy with height cap `τ`.
    Tiered(u8),
    /// Each new sequence adopts every earlier commit at its first step: the
    /// smallest state, and the most re-salting.
    Full,
    /// Hybrid, not Alex's design: one sequence spans every session (the
    /// spike's single log, so a persistent or key-derived `K_root`), with
    /// Alex's per-peak signing. No adoption, no re-salting.
    OneLog,
}

impl Policy {
    pub fn label(&self) -> String {
        match self {
            Self::None => "alex, no adoption".into(),
            Self::Tiered(t) => format!("alex, tiered τ={t}"),
            Self::Full => "alex, full adoption".into(),
            Self::OneLog => "hybrid: one log, per-peak σ".into(),
        }
    }
}

/// A maximal stretch of a sequence whose leaves are consecutive commits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Run {
    idx: u64,
    gid: u64,
    len: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Seq {
    n: u64,
    runs: Vec<Run>,
}

impl Seq {
    pub fn len(&self) -> u64 {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    fn push(&mut self, gid: u64, len: u64) {
        match self.runs.last_mut() {
            Some(r) if r.gid + r.len == gid => r.len += len,
            _ => self.runs.push(Run {
                idx: self.n,
                gid,
                len,
            }),
        }

        self.n += len;
    }

    /// Runs clipped to the leaf indices `[lo, hi)`.
    fn clipped(&self, lo: u64, hi: u64) -> impl Iterator<Item = Run> + '_ {
        let first = self.runs.partition_point(|r| r.idx + r.len <= lo);
        self.runs[first..]
            .iter()
            .take_while(move |r| r.idx < hi)
            .map(move |r| {
                let a = r.idx.max(lo);
                let b = (r.idx + r.len).min(hi);
                Run {
                    idx: a,
                    gid: r.gid + (a - r.idx),
                    len: b - a,
                }
            })
    }

    /// Leaf indices of `p` whose commits are in `target`.
    fn revealed(&self, p: Peak, target: &IntervalSet) -> IntervalSet {
        let mut out = IntervalSet::new();
        for r in self.clipped(p.start, p.end_excl()) {
            for &(lo, hi) in target.clip(r.gid, r.gid + r.len).as_slice() {
                out.insert(r.idx + (lo - r.gid), r.idx + (hi - r.gid));
            }
        }

        out
    }

    /// Commits under `p`.
    fn gids(&self, p: Peak) -> IntervalSet {
        let mut out = IntervalSet::new();
        for r in self.clipped(p.start, p.end_excl()) {
            out.insert(r.gid, r.gid + r.len);
        }

        out
    }
}

/// A `PeakProof` revealing the leaf indices `revealed` of `p` (§4.1, §8.1).
/// `wide` keeps the single peak seed (non-redacting); otherwise one seed per
/// cover block of each revealed run.
pub fn peak_proof(p: Peak, revealed: &IntervalSet, wide: bool) -> PeakCost {
    let mut runs = Vec::new();
    let mut seeds = 0;
    let mut digests = 0;
    let mut hidden = 0;
    let mut pos = p.start;
    for &(lo, hi) in revealed.clip(p.start, p.end_excl()).as_slice() {
        if lo > pos {
            runs.push(lo - pos);
            digests += cover_len(pos, lo - pos);
            hidden += lo - pos;
        }

        runs.push(hi - lo);
        seeds += cover_len(lo, hi - lo);
        pos = hi;
    }

    if pos < p.end_excl() {
        runs.push(p.end_excl() - pos);
        digests += cover_len(pos, p.end_excl() - pos);
        hidden += p.end_excl() - pos;
    }

    PeakCost {
        material: Material {
            digests,
            seeds: if wide { 1 } else { seeds },
            sigs: 1,
            header: SEQ_ID + 1 + INDEX + 1 + runs.iter().map(|&r| varint_len(r)).sum::<u64>(),
        },
        hidden,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PeakCost {
    pub material: Material,
    /// Leaves under the peak that the proof does not reveal: their count is
    /// visible in `run_lengths`.
    pub hidden: u64,
}

/// Totals over a workload's commits.
#[derive(Clone, Copy, Debug, Default, serde::Serialize)]
pub struct Totals {
    pub commits: u64,
    pub adopted: u64,
    pub sigs: u64,
    /// What the writer sends per step, as specified (loose proof with its
    /// sibling hashes, plus any adoption record).
    pub update: Material,
    /// The same without the loose proof's sibling hashes, which a full holder
    /// can recompute.
    pub update_elided: Material,
}

/// The cost of covering a set of commits with retained peaks.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Cover {
    pub material: Material,
    pub proofs: u64,
    pub sequences: u64,
    pub hidden: u64,
    /// Hidden leaves that are in the caller's sensitive set (e.g. the commits
    /// a fork cuts): the witness reveals how many there are.
    pub exposed: u64,
    /// The chosen `(sequence, peak)` pairs, in choice order.
    #[serde(skip)]
    pub chosen: Vec<(usize, Peak)>,
    /// Per chosen peak: whether its proof reveals the wider `reveal` set
    /// (see [`Model::cover_revealing`]) rather than only the target.
    #[serde(skip)]
    pub reveal_wide: Vec<bool>,
}

pub struct Model {
    policy: Policy,
    seqs: Vec<Seq>,
    /// First commit of each sequence's session.
    session_start: Vec<u64>,
    gids: u64,
    /// Commits not in the current sequence whose tallest known peak is below
    /// `τ` (tiered only), with that height.
    pending: BTreeMap<u64, u8>,
    pending_by_height: [u64; 64],
    /// Earlier tallest height of each commit the current sequence adopted.
    adopted_from: HashMap<u64, u8>,
    pub totals: Totals,
}

impl Model {
    pub fn new(policy: Policy) -> Self {
        Self {
            policy,
            seqs: vec![Seq::default()],
            session_start: vec![0],
            gids: 0,
            pending: BTreeMap::new(),
            pending_by_height: [0; 64],
            adopted_from: HashMap::new(),
            totals: Totals::default(),
        }
    }

    pub fn commits(&self) -> u64 {
        self.gids
    }

    pub fn sequences(&self) -> &[Seq] {
        &self.seqs
    }

    fn current(&self) -> &Seq {
        self.seqs.last().expect("always one sequence")
    }

    /// End the current session; the next commit starts a new sequence.
    pub fn new_session(&mut self) {
        if self.current().is_empty() || self.policy == Policy::OneLog {
            return;
        }

        if let Policy::Tiered(tau) = self.policy {
            let cur = self.current().clone();
            for &p in peaks(cur.n).as_slice().iter().filter(|p| p.height < tau) {
                for r in cur.clipped(p.start, p.end_excl()) {
                    for gid in r.gid..r.gid + r.len {
                        let before = self.adopted_from.get(&gid).copied().unwrap_or(0);
                        self.pend(gid, before.max(p.height));
                    }
                }
            }
        }

        self.adopted_from.clear();
        self.seqs.push(Seq::default());
        self.session_start.push(self.gids);
    }

    fn pend(&mut self, gid: u64, height: u8) {
        if let Some(old) = self.pending.insert(gid, height) {
            self.pending_by_height[old as usize] -= 1;
        }

        self.pending_by_height[height as usize] += 1;
    }

    /// Commits to adopt before the next own commit, in causal order.
    fn choose_adoption(&mut self) -> Vec<u64> {
        match self.policy {
            Policy::None | Policy::OneLog => Vec::new(),
            Policy::Full => {
                if self.current().is_empty() {
                    (0..self.gids).collect()
                } else {
                    Vec::new()
                }
            }

            Policy::Tiered(tau) => {
                for j in (1..=tau).rev() {
                    let low: u64 = self.pending_by_height[..j as usize].iter().sum();
                    if low > 0 && low >= (1u64 << j) - 1 {
                        let chosen: Vec<(u64, u8)> = self
                            .pending
                            .iter()
                            .filter(|&(_, &h)| h < j)
                            .map(|(&g, &h)| (g, h))
                            .collect();
                        for &(g, h) in &chosen {
                            self.pending.remove(&g);
                            self.pending_by_height[h as usize] -= 1;
                            self.adopted_from.insert(g, h);
                        }

                        return chosen.into_iter().map(|(g, _)| g).collect();
                    }
                }

                Vec::new()
            }
        }
    }

    /// One step: adopt per the policy, then append the next own commit.
    /// Returns the adopted commits, in leaf order.
    pub fn commit(&mut self) -> Vec<u64> {
        let adopted = self.choose_adoption();
        let gid = self.gids;
        let n_before = self.current().n;
        let seq = self.seqs.last_mut().expect("always one sequence");
        let mut adopted_runs = 0u64;
        let mut i = 0;
        while i < adopted.len() {
            let mut j = i + 1;
            while j < adopted.len() && adopted[j] == adopted[j - 1] + 1 {
                j += 1;
            }

            seq.push(adopted[i], (j - i) as u64);
            adopted_runs += 1;
            i = j;
        }

        seq.push(gid, 1);
        let k = seq.n - 1;
        let new_peaks = peaks(k + 1)
            .as_slice()
            .iter()
            .filter(|p| p.end_excl() > n_before)
            .count() as u64;

        let m = adopted.len() as u64;
        let own = Material {
            digests: u64::from((k + 1).trailing_zeros()),
            seeds: 1,
            sigs: 1,
            header: SEQ_ID + INDEX,
        };
        let record = Material {
            digests: 0,
            seeds: new_peaks - 1,
            sigs: new_peaks - 1,
            header: adopted_runs * (SEQ_ID + 2 * INDEX),
        };
        let step = own + if m > 0 { record } else { Material::default() };
        self.totals.commits += 1;
        self.totals.adopted += m;
        self.totals.sigs += new_peaks;
        self.totals.update += step;
        self.totals.update_elided += Material { digests: 0, ..step };
        self.gids += 1;
        adopted
    }

    /// The sequence whose session wrote `gid`.
    fn home(&self, gid: u64) -> usize {
        self.session_start.partition_point(|&s| s <= gid) - 1
    }

    /// Active peaks of every sequence from `home(first)` on, newest first.
    fn candidates(&self, first: u64) -> Vec<(usize, Peak)> {
        (self.home(first)..self.seqs.len())
            .rev()
            .flat_map(|s| {
                peaks(self.seqs[s].n)
                    .as_slice()
                    .iter()
                    .map(move |&p| (s, p))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// Cover `target` with active peaks, best ratio of newly covered commits
    /// per byte first (spec §8.2 step 2). Each chosen peak reveals every target
    /// commit under it. `wide` keeps peak seeds (non-redacting). Hidden leaves
    /// in `sensitive` are counted in [`Cover::exposed`].
    pub fn cover(
        &self,
        target: &IntervalSet,
        wide: bool,
        sensitive: Option<&IntervalSet>,
    ) -> Cover {
        self.cover_impl(target, wide, sensitive, None)
    }

    /// Cover `target` with redacted slices, where each proof may also reveal
    /// any commit in `reveal` (a superset the recipient already holds, such as
    /// the rest of a fork's kept history) when that is cheaper: revealing
    /// costs salt openings, hiding costs digests.
    pub fn cover_revealing(
        &self,
        target: &IntervalSet,
        reveal: &IntervalSet,
        sensitive: &IntervalSet,
    ) -> Cover {
        self.cover_impl(target, false, Some(sensitive), Some(reveal))
    }

    fn cover_impl(
        &self,
        target: &IntervalSet,
        wide: bool,
        sensitive: Option<&IntervalSet>,
        reveal: Option<&IntervalSet>,
    ) -> Cover {
        let Some(&(first, _)) = target.as_slice().first() else {
            return Cover::default();
        };

        let options: Vec<(usize, Peak, PeakCost, IntervalSet, bool)> = self
            .candidates(first)
            .into_iter()
            .filter_map(|(s, p)| {
                let seq = &self.seqs[s];
                let covers = seq.gids(p).intersect(target);
                (!covers.is_empty()).then(|| {
                    let narrow = peak_proof(p, &seq.revealed(p, target), wide);
                    let (cost, reveal_wide) = match reveal {
                        Some(rv) => {
                            let broad = peak_proof(p, &seq.revealed(p, rv), wide);
                            if broad.material.framed() < narrow.material.framed() {
                                (broad, true)
                            } else {
                                (narrow, false)
                            }
                        }

                        None => (narrow, false),
                    };
                    (s, p, cost, covers, reveal_wide)
                })
            })
            .collect();

        let mut uncovered = target.clone();
        let mut out = Cover::default();
        let mut used = std::collections::BTreeSet::new();
        let mut taken = vec![false; options.len()];
        while !uncovered.is_empty() {
            let best = options
                .iter()
                .enumerate()
                .filter(|(i, _)| !taken[*i])
                .map(|(i, (_, _, cost, covers, _))| {
                    let gain = covers.intersect(&uncovered).measure();
                    (i, gain as f64 / cost.material.framed() as f64, gain)
                })
                .filter(|&(_, _, gain)| gain > 0)
                .max_by(|a, b| a.1.total_cmp(&b.1));
            let Some((i, _, _)) = best else {
                panic!("target not coverable: every commit is in some peak");
            };

            taken[i] = true;
            let (s, p, cost, covers, reveal_wide) = &options[i];
            uncovered = uncovered.minus(covers);
            out.material += cost.material;
            out.proofs += 1;
            out.hidden += cost.hidden;
            if let Some(sens) = sensitive {
                out.exposed += self.seqs[*s].gids(*p).intersect(sens).measure();
            }
            out.chosen.push((*s, *p));
            out.reveal_wide.push(*reveal_wide);
            used.insert(*s);
        }

        out.sequences = used.len() as u64;
        out
    }

    /// What a full holder keeps: for every commit one covering active peak,
    /// as (σ, seed) per peak plus the sequence ID. Newest sequences first, so
    /// adopted commits drop their older peaks.
    pub fn holder_state(&self) -> Cover {
        let mut covered = IntervalSet::new();
        let mut out = Cover::default();
        for s in (0..self.seqs.len()).rev() {
            let seq = &self.seqs[s];
            let mut kept = 0;
            for &p in peaks(seq.n).as_slice() {
                let g = seq.gids(p);
                if !g.minus(&covered).is_empty() {
                    covered.union(&g);
                    kept += 1;
                }
            }

            if kept > 0 {
                out.material += Material {
                    digests: 0,
                    seeds: kept,
                    sigs: kept,
                    header: SEQ_ID,
                };
                out.proofs += kept;
                out.sequences += 1;
            }
        }

        out
    }

    /// Fork keeping commits `[0, cut)`, redacting the rest (§8.3): full-peak
    /// proofs for peaks wholly kept, redacted slices for straddling ones.
    /// Newest sequences first, as for [`Self::holder_state`].
    pub fn fork(&self, cut: u64) -> Cover {
        let kept = IntervalSet::single(0, cut);
        let mut covered = IntervalSet::new();
        let mut out = Cover::default();
        let mut used = std::collections::BTreeSet::new();
        for s in (0..self.seqs.len()).rev() {
            let seq = &self.seqs[s];
            for &p in peaks(seq.n).as_slice() {
                let g = seq.gids(p).intersect(&kept);
                if g.minus(&covered).is_empty() {
                    continue;
                }

                covered.union(&g);
                let cost = peak_proof(p, &seq.revealed(p, &kept), false);
                out.material += cost.material;
                out.proofs += 1;
                out.hidden += cost.hidden;
                out.exposed += cost.hidden;
                used.insert(s);
            }
        }

        out.sequences = used.len() as u64;
        out
    }

    /// Cheapest single-commit proof for `gid` from the active peaks.
    pub fn single(&self, gid: u64) -> Material {
        self.cover(&IntervalSet::single(gid, gid + 1), true, None)
            .material
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    use twinpeaks::{Digest, Domain, PublicKey, RootSeed, Signature, Writer, slice_proof_with};

    fn digest(i: u64) -> Digest {
        Digest(*blake3::hash(&i.to_le_bytes()).as_bytes())
    }

    #[test]
    fn loose_proofs_and_new_peaks_match_twinpeaks_writer() {
        let sk = SigningKey::from_bytes(&[7; 32]);
        let author = PublicKey(sk.verifying_key().to_bytes());
        let mut w = Writer::new(Domain::DEFAULT, author, RootSeed::from_bytes([1; 16]));
        let sign = |m: &[u8; 32]| Signature(sk.sign(m).to_bytes());

        // Adoption sizes exercise multi-peak steps (§6.2 step 3).
        let plan: [u64; 9] = [0, 0, 3, 0, 7, 1, 0, 12, 0];
        let mut model_seq = Seq::default();
        let mut gid = 1000u64;
        for &m in &plan {
            let adopted: Vec<Digest> = (0..m).map(|i| digest(gid + i)).collect();
            let n_before = model_seq.n;
            model_seq.push(gid, m + 1);
            let out = w.step(&adopted, digest(gid + m), sign).expect("valid step");
            let k = model_seq.n - 1;
            let new_peaks = peaks(k + 1)
                .as_slice()
                .iter()
                .filter(|p| p.end_excl() > n_before)
                .count();
            assert_eq!(out.own_proof.hashes.len() as u32, (k + 1).trailing_zeros());
            assert_eq!(out.extra.len() + 1, new_peaks, "step adopting {m}");
            gid += m + 1;
        }
    }

    #[test]
    fn peak_proof_matches_twinpeaks_slicer() {
        let sk = SigningKey::from_bytes(&[2; 32]);
        let author = PublicKey(sk.verifying_key().to_bytes());
        let mut w = Writer::new(Domain::DEFAULT, author, RootSeed::from_bytes([4; 16]));
        let sign = |m: &[u8; 32]| Signature(sk.sign(m).to_bytes());
        let ds: Vec<Digest> = (0..64).map(digest).collect();
        let mut last = None;
        for &d in &ds {
            last = Some(w.step(&[], d, sign).expect("valid step"));
        }

        // n = 64: one active peak of height 6. Build its full-peak proof.
        let out = last.expect("64 steps");
        let peak = Peak {
            height: 6,
            start: 0,
        };
        let full = twinpeaks::PeakProof::full_peak(
            author,
            w.sequence_id(),
            peak,
            out.own_proof.seeds[0],
            ds.clone(),
            out.own_proof.signature,
        );

        let keeps: [&[(u64, u64)]; 5] = [
            &[(0, 64)],
            &[(0, 37)],
            &[(5, 6)],
            &[(3, 9), (20, 41), (63, 64)],
            &[(1, 2), (62, 63)],
        ];
        for keep in keeps {
            let mut revealed = IntervalSet::new();
            for &(a, b) in keep {
                revealed.insert(a, b);
            }

            for redact in [false, true] {
                let sliced = slice_proof_with(
                    &full,
                    |d: &Digest| *d,
                    |i| revealed.as_slice().iter().any(|&(a, b)| a <= i && i < b),
                    redact,
                )
                .expect("non-empty keep");
                let model = peak_proof(peak, &revealed, !redact);
                assert_eq!(
                    model.material.digests,
                    sliced.hashes.len() as u64,
                    "{keep:?}"
                );
                assert_eq!(model.material.seeds, sliced.seeds.len() as u64, "{keep:?}");
                let header_runs: u64 = sliced.run_lengths.iter().map(|&r| varint_len(r)).sum();
                assert_eq!(model.material.header, SEQ_ID + 1 + INDEX + 1 + header_runs);
            }
        }
    }

    #[test]
    fn no_adoption_state_matches_closed_form() {
        let lengths = [700u64, 13, 4096, 1, 999];
        let mut m = Model::new(Policy::None);
        for &l in &lengths {
            m.new_session();
            for _ in 0..l {
                m.commit();
            }
        }

        let peaks: u64 = lengths.iter().map(|l| u64::from(l.count_ones())).sum();
        let state = m.holder_state();
        assert_eq!(state.proofs, peaks);
        assert_eq!(state.material.payload(), peaks * 80);
    }

    #[test]
    fn full_adoption_state_is_one_log() {
        let mut m = Model::new(Policy::Full);
        for l in [700u64, 13, 4096] {
            m.new_session();
            for _ in 0..l {
                m.commit();
            }
        }

        let n = 700 + 13 + 4096u64;
        assert_eq!(m.holder_state().proofs, u64::from(n.count_ones()));
        assert_eq!(m.totals.adopted, 700 + 713);
    }

    #[test]
    fn tiered_adoption_bounds_state() {
        let mut m = Model::new(Policy::Tiered(8));
        for _ in 0..200 {
            m.new_session();
            for _ in 0..700 {
                m.commit();
            }
        }

        let none_peaks = 200 * u64::from(700u64.count_ones());
        assert!(
            m.holder_state().proofs < none_peaks,
            "{:?}",
            m.holder_state()
        );
        assert!(m.totals.adopted > 0);
    }
}
