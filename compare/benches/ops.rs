//! CPU cost of each operation, both designs, real Ed25519 throughout.
//!
//! The logs are prefilled to `N` leaves (one session, no adoption) so the
//! peak layout is mixed rather than a single power of two.

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use ed25519_dalek::{Signer, SigningKey};
use twinpeaks::{
    Digest, Domain, IdentityResolver, Peak, PeakProof, PublicKey, RootSeed, SequenceTracker,
    Signature, StepOutcome, StepOutput, Writer, slice_proof_with, verify_proof,
};
use twinpeaks_compare::single_root;

/// 2^16 + 2^12 + 2^9 + 2^3 + 2^0: five active peaks.
const N: u64 = 70_153;
const BATCH: u64 = 256;
const DOC: [u8; 32] = [9; 32];

fn digest(i: u64) -> Digest {
    Digest(*blake3::hash(&i.to_le_bytes()).as_bytes())
}

fn key() -> SigningKey {
    SigningKey::from_bytes(&[7; 32])
}

struct Alex {
    sk: SigningKey,
    author: PublicKey,
    writer: Writer,
    outputs: Vec<StepOutput>,
    digests: Vec<Digest>,
}

impl Alex {
    fn new(n: u64) -> Self {
        let sk = key();
        let author = PublicKey(sk.verifying_key().to_bytes());
        let mut writer = Writer::new(Domain::DEFAULT, author, RootSeed::from_bytes([1; 16]));
        let digests: Vec<Digest> = (0..n).map(digest).collect();
        let outputs = digests
            .iter()
            .map(|&d| {
                writer
                    .step(&[], d, |m| Signature(sk.sign(m).to_bytes()))
                    .expect("valid step")
            })
            .collect();
        Self {
            sk,
            author,
            writer,
            outputs,
            digests,
        }
    }

    fn tracker(&self, upto: u64) -> SequenceTracker {
        let mut t = SequenceTracker::new(Domain::DEFAULT, self.author, self.writer.sequence_id());
        for i in 0..upto as usize {
            admit(&mut t, self.digests[i], &self.outputs[i]);
        }

        t
    }

    /// Full-peak proof of the active peak containing leaf `i` (at count `N`).
    fn full_peak(&self, tracker: &SequenceTracker, i: u64) -> PeakProof<Digest> {
        let ps = tracker
            .snapshot_peaks()
            .into_iter()
            .find(|s| s.peak.contains_index(i))
            .expect("active peak");
        let entries = self.digests[ps.peak.start as usize..ps.peak.end_excl() as usize].to_vec();
        PeakProof::full_peak(
            self.author,
            self.writer.sequence_id(),
            ps.peak,
            ps.seed,
            entries,
            ps.signature,
        )
    }
}

fn admit(t: &mut SequenceTracker, d: Digest, out: &StepOutput) {
    let vp = verify_proof(&Domain::DEFAULT, &out.own_proof, &IdentityResolver).expect("verifies");
    match t.admit_step(d, &[], &out.extra, &out.own_proof, vp.root, true) {
        StepOutcome::Advanced { .. } => {}
        StepOutcome::Fallback(_) => panic!("contiguous honest step"),
    }
}

fn single_writer(
    n: u64,
) -> (
    single_root::Writer,
    Vec<single_root::CommitOutput>,
    Vec<Digest>,
) {
    let mut w = single_root::Writer::new(key(), DOC);
    let digests: Vec<Digest> = (0..n).map(digest).collect();
    let outs = digests.iter().map(|&d| w.append(d)).collect();
    (w, outs, digests)
}

fn primitives(c: &mut Criterion) {
    let sk = key();
    let vk = sk.verifying_key();
    let msg = [3u8; 32];
    let sig = sk.sign(&msg);
    let mut g = c.benchmark_group("primitive");
    g.bench_function("ed25519 sign", |b| b.iter(|| sk.sign(&msg)));
    g.bench_function("ed25519 verify_strict", |b| {
        b.iter(|| vk.verify_strict(&msg, &sig))
    });
    g.bench_function("blake3 node hash", |b| {
        let x = twinpeaks::NodeHash([1; 32]);
        b.iter(|| twinpeaks::hash_node(&x, &x))
    });
    g.finish();
}

fn writer_commit(c: &mut Criterion) {
    let mut g = c.benchmark_group("writer per commit");
    g.throughput(Throughput::Elements(1));

    let mut alex = Alex::new(N);
    let mut i = N;
    g.bench_function("alex", |b| {
        b.iter(|| {
            i += 1;
            let sk = &alex.sk;
            alex.writer
                .step(&[], digest(i), |m| Signature(sk.sign(m).to_bytes()))
                .expect("valid step")
        })
    });

    let (mut w, _, _) = single_writer(N);
    let mut j = N;
    g.bench_function("single root", |b| {
        b.iter(|| {
            j += 1;
            w.append(digest(j))
        })
    });
    g.finish();
}

fn holder_admit(c: &mut Criterion) {
    let mut g = c.benchmark_group("full holder per commit");
    g.throughput(Throughput::Elements(BATCH));

    let alex = Alex::new(N + BATCH);
    let tracker = alex.tracker(N);
    g.bench_function("alex", |b| {
        b.iter_batched(
            || tracker.clone(),
            |mut t| {
                for i in N..N + BATCH {
                    admit(&mut t, alex.digests[i as usize], &alex.outputs[i as usize]);
                }
            },
            BatchSize::LargeInput,
        )
    });

    let (w, outs, ds) = single_writer(N + BATCH);
    let mut holder = single_root::Holder::new(w.vk(), w.doc(), w.lag());
    for i in 0..N as usize {
        holder.admit(ds[i], &outs[i]).expect("honest");
    }

    g.bench_function("single root", |b| {
        b.iter_batched(
            || holder.clone(),
            |mut h| {
                for i in N..N + BATCH {
                    h.admit(ds[i as usize], &outs[i as usize]).expect("honest");
                }
            },
            BatchSize::LargeInput,
        )
    });
    g.finish();
}

fn partial_verify(c: &mut Criterion) {
    let mut g = c.benchmark_group("partial verifier, one commit k back");
    let alex = Alex::new(N);
    let tracker = alex.tracker(N);
    let (w, _, ds) = single_writer(N);
    for k in [0u64, 1, 100, 10_000] {
        let i = N - 1 - k;
        let full = alex.full_peak(&tracker, i);
        let one = slice_proof_with(&full, |d: &Digest| *d, |x| x == i, false).expect("slice");
        g.bench_with_input(BenchmarkId::new("alex", k), &one, |b, p| {
            b.iter(|| verify_proof(&Domain::DEFAULT, p, &IdentityResolver).expect("verifies"))
        });

        let proof = w.prove(N, i, i + 1);
        let d = [ds[i as usize]];
        g.bench_with_input(BenchmarkId::new("single root", k), &proof, |b, p| {
            b.iter(|| single_root::verify(&w.vk(), &w.doc(), w.lag(), p, &d).expect("verifies"))
        });
    }

    g.finish();
}

fn fragment_verify(c: &mut Criterion) {
    let mut g = c.benchmark_group("verify a 256-commit fragment");
    g.throughput(Throughput::Elements(256));
    let alex = Alex::new(N);
    let tracker = alex.tracker(N);

    // [65536, 65792) is an aligned 2^8 block inside the 2^12 peak.
    let (a, b) = (65_536u64, 65_792u64);
    let full = alex.full_peak(&tracker, a);
    let sliced =
        slice_proof_with(&full, |d: &Digest| *d, |x| (a..b).contains(&x), false).expect("slice");
    g.bench_function("alex (boundary slice of the 2^12 peak)", |bch| {
        bch.iter(|| verify_proof(&Domain::DEFAULT, &sliced, &IdentityResolver).expect("verifies"))
    });

    let (w, _, ds) = single_writer(N);
    let proof = w.prove(b, a, b);
    g.bench_function("single root (exact σ)", |bch| {
        bch.iter(|| {
            single_root::verify(
                &w.vk(),
                &w.doc(),
                w.lag(),
                &proof,
                &ds[a as usize..b as usize],
            )
            .expect("verifies")
        })
    });
    g.finish();
}

fn fork_build(c: &mut Criterion) {
    let mut g = c.benchmark_group("build fork witness, 1000 missing");
    let alex = Alex::new(N);
    let tracker = alex.tracker(N);
    let cut = N - 1000;

    // Peaks wholly before `cut` keep their stored full-peak proofs; only the
    // straddling peak is sliced and redacted.
    let straddling = alex.full_peak(&tracker, cut);
    let Peak { start, .. } = straddling.peak();
    assert!(start < cut);
    g.bench_function("alex (redact straddling peak)", |b| {
        b.iter(|| slice_proof_with(&straddling, |d: &Digest| *d, |x| x < cut, true).expect("slice"))
    });

    let (w, _, _) = single_writer(N);
    g.bench_function("single root", |b| b.iter(|| w.prove(N, 0, cut)));
    g.finish();
}

criterion_group!(
    benches,
    primitives,
    writer_commit,
    holder_admit,
    partial_verify,
    fragment_verify,
    fork_build
);
criterion_main!(benches);
