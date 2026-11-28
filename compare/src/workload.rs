//! Workloads, taken from the spike's `sim/sessions.py` so the numbers line up
//! with the PDF.

use crate::rng::Rng;

/// A signer writing one document over many sessions (process lifetimes).
#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct Scenario {
    pub name: &'static str,
    pub sessions: usize,
    /// Median commits per session (lognormal).
    pub median: f64,
    pub sigma: f64,
    /// Independent runs to average over.
    pub runs: usize,
}

impl Scenario {
    pub fn session_lengths(&self, rng: &mut Rng) -> Vec<u64> {
        (0..self.sessions)
            .map(|_| (rng.lognormal(self.median.ln(), self.sigma) as u64).max(1))
            .collect()
    }
}

/// Calibrated in the spike to the timestamped editing traces: 95 sessions,
/// median 695 commits, mean about 2,500.
pub const SCENARIOS: [Scenario; 3] = [
    Scenario {
        name: "typical",
        sessions: 40,
        median: 700.0,
        sigma: 1.5,
        runs: 20,
    },
    Scenario {
        name: "long-lived",
        sessions: 1000,
        median: 700.0,
        sigma: 1.5,
        runs: 5,
    },
    Scenario {
        name: "bot",
        sessions: 60,
        median: 1_500_000.0,
        sigma: 0.7,
        runs: 3,
    },
];

/// Sedimentree-style fragment ends: a commit closes a fragment when its
/// digest has `level` leading zero bits, so fragments average `2^level`
/// commits. Returns inclusive end indices; the last fragment may be open
/// (not returned).
pub fn fragment_ends(n: u64, level: u32, rng: &mut Rng) -> Vec<u64> {
    let mask = (1u64 << level) - 1;
    (0..n).filter(|_| rng.next_u64() & mask == 0).collect()
}
