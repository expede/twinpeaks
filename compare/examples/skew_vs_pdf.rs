//! Recompute the PDF's proof-size table (design-space, "As tbl:exhaustive, for
//! 20,000 samples of n in [2·10⁴, 10⁶)") with the generic engine, to check the
//! skew list here is the PDF's: plain MMR (no lag) and the compact skew list,
//! digests to prove the item k back (k = 1 is the newest), bagged oldest first.

use twinpeaks_compare::{
    index::{Layout, SKEW_VARIANTS, View},
    rng::Rng,
};

fn main() {
    let mut rng = Rng::new(7);
    let ks = [1u64, 2, 3, 10, 100, 1_000, 10_000];
    let samples = 20_000;
    println!(
        "| k back | MMR avg / worst | skew avg / worst | PDF: MMR avg / worst | PDF: skew avg / worst |"
    );
    println!("|---|---|---|---|---|");
    let pdf = [
        ("2.0", 17, "1.5", 2),
        ("3.5", 17, "3.0", 4),
        ("4.3", 17, "4.3", 6),
        ("6.9", 19, "7.9", 20),
        ("11.9", 24, "16.0", 38),
        ("16.9", 27, "24.4", 43),
        ("21.7", 31, "32.4", 48),
    ];
    for (idx, &k) in ks.iter().enumerate() {
        let (mut sm, mut ss, mut wm, mut ws) = (0u64, 0u64, 0u64, 0u64);
        let mut draw = rng.clone();
        for _ in 0..samples {
            let n = 20_000 + draw.next_u64() % (1_000_000 - 20_000);
            let i = n - k;
            let m = View::new(Layout::Mmr { lag: 0 }, n);
            let s = View::new(SKEW_VARIANTS[0], n);
            let dm = m.digests(m.root(), i, i + 1);
            let ds = s.digests(s.root(), i, i + 1);
            sm += dm;
            ss += ds;
            wm = wm.max(dm);
            ws = ws.max(ds);
        }
        let (pm, pwm, ps, pws) = pdf[idx];
        println!(
            "| {k} | {:.1} / {wm} | {:.1} / {ws} | {pm} / {pwm} | {ps} / {pws} |",
            sm as f64 / samples as f64,
            ss as f64 / samples as f64
        );
        rng.next_u64();
    }
}
