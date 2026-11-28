//! Where does twinpeaks' per-step writer time go? `Writer::complete_step`
//! verifies every signature it is handed (§6.2 phase 2), so a step costs a
//! sign, a strict verify, and the keyless `prepare_step` work timed here.

use std::time::Instant;

use ed25519_dalek::{Signer, SigningKey};
use twinpeaks::{Digest, Domain, PublicKey, RootSeed, Signature, Writer};

fn main() {
    let sk = SigningKey::from_bytes(&[7; 32]);
    let author = PublicKey(sk.verifying_key().to_bytes());
    let mut w = Writer::new(Domain::DEFAULT, author, RootSeed::from_bytes([1; 16]));
    let sign = |m: &[u8; 32]| Signature(sk.sign(m).to_bytes());
    let mut i = 0u64;
    for target in [1u64 << 10, 1 << 14, 1 << 17] {
        while i < target {
            w.step(&[], Digest([i as u8; 32]), sign).expect("step");
            i += 1;
        }

        let reps = 20_000;
        let t = Instant::now();
        for r in 0..reps {
            std::hint::black_box(w.prepare_step(&[], Digest([r as u8; 32])));
        }

        let prepare = t.elapsed().as_secs_f64() * 1e6 / reps as f64;
        let t = Instant::now();
        for _ in 0..reps / 10 {
            w.step(&[], Digest([i as u8; 32]), sign).expect("step");
            i += 1;
        }

        let step = t.elapsed().as_secs_f64() * 1e6 / (reps / 10) as f64;
        println!("n ≈ {target:>7}: prepare_step {prepare:.2} µs, full step {step:.2} µs");
    }
}
