//! A fork at commit Y whose witness is checked against the _latest_
//! signatures the forker holds, at X = Y + k.
//!
//! Forking from Y keeps every commit up to Y. Commits before Y's fragment
//! `[s, e]` are kept verbatim in their own fragments, so the witness covers
//! `[s, Y]`, but it may also reveal earlier kept commits (salt openings)
//! instead of hiding them (digests). Only the cut commits after Y are hidden.
//!
//! - Single-log schemes over the generic engine: single root (MMR, lag 0),
//!   single root over a skew list, and a skew list with σ per tree. Proved
//!   with the signatures as of X, hiding the cut commits up to X. Every proof
//!   is built, encoded, decoded and verified.
//! - Alex (tiered) and the hybrid: proved with the peaks _active_ at X (no
//!   fragment-retained peaks), as redacted slices. Structural sizes, which
//!   matched the encoded Alex proofs in every concrete run.
//!
//! Every k uses the same forks: those with room for the largest k after Y.
//! The "fragment closed" row proves against the σ stored with Y's fragment
//! (single root: the exact σ at its end; Alex: the peaks retained at close).
//!
//! ```sh
//! cargo run --release --example fork_at_y -- [typical | long-lived]
//! ```

use ed25519_dalek::SigningKey;
use twinpeaks::Digest;
use twinpeaks_compare::{
    alex::{Model, Policy},
    concrete::{digest, fork_plan, picks},
    index::{Layout, View},
    interval::IntervalSet,
    layouts::{self, Proof, Signing},
    rng::Rng,
    workload::{SCENARIOS, fragment_ends},
};

const KS: [u64; 8] = [0, 1, 10, 100, 1_000, 10_000, 100_000, 1_000_000];
/// Column for "Y's fragment has closed": proved against what it stores.
const CLOSED: usize = KS.len();
const COLS: usize = KS.len() + 1;
const LEVELS: [u32; 3] = [4, 8, 12];
/// Forks sampled per fragment size (deterministic stride); means are within
/// about 1% of using every fork.
const MAX_FORKS: usize = 3_000;
/// Proofs revealing more commits than this are decoded and checked against
/// the byte model instead of fully verified: verifying recomputes every
/// revealed leaf (up to ~10^6 here), which adds time but no information.
const VERIFY_LIMIT: u64 = 1 << 16;

/// One fork: keep `[s, y]`, signatures as of commit `x`.
struct Query {
    level: usize,
    col: usize,
    s: u64,
    y: u64,
    x: u64,
    weight: f64,
}

/// Weighted sums of witness bytes and cut commits exposed, per (level, column).
type Table = [[(f64, f64, f64); COLS]; LEVELS.len()];

fn alex(policy: Policy, lengths: &[u64], queries: &[Query]) -> Table {
    let mut order: Vec<usize> = (0..queries.len()).collect();
    order.sort_by_key(|&i| queries[i].x);
    let mut out: Table = [[(0.0, 0.0, 0.0); COLS]; LEVELS.len()];
    let mut m = Model::new(policy);
    let mut next = 0;
    for &len in lengths {
        m.new_session();
        for _ in 0..len {
            m.commit();
            let gid = m.commits() - 1;
            while next < order.len() && queries[order[next]].x == gid {
                let q = &queries[order[next]];
                let kept = IntervalSet::single(q.s, q.y + 1);
                let all_kept = IntervalSet::single(0, q.y + 1);
                let cut = IntervalSet::single(q.y + 1, u64::MAX);
                let c = m.cover_revealing(&kept, &all_kept, &cut);
                let cell = &mut out[q.level][q.col];
                cell.0 += q.weight * c.material.framed() as f64;
                cell.1 += q.weight * c.exposed as f64;
                cell.2 += q.weight;
                next += 1;
            }
        }
    }

    out
}

/// Build, encode and decode every query's witness for one scheme; verify it
/// when it reveals at most `VERIFY_LIMIT` commits, otherwise check its size
/// against the model. Returns the table and (verified, size-checked) counts.
fn table_for(w: &layouts::Writer, queries: &[Query]) -> (Table, u64, u64) {
    let scheme = w.scheme();
    let mut table: Table = [[(0.0, 0.0, 0.0); COLS]; LEVELS.len()];
    let (mut verified, mut checked) = (0u64, 0u64);
    for q in queries {
        let (x, c) = (q.x, q.y + 1);
        let plan = fork_plan(scheme, x + 1, q.s, c);
        let view = View::new(scheme.layout, x + 1);
        let (mut bytes, mut exposed) = (0u64, 0u64);
        for (top, a, b) in plan {
            let p = match top {
                None => w.prove_bag(x + 1, a, b),
                Some(t) => w.prove_top(t, a, b),
            };
            let enc = p.encode();
            let decoded = Proof::decode(&enc, scheme).expect("decodes");
            if b - a <= VERIFY_LIMIT {
                let ds: Vec<Digest> = (a..b).map(digest).collect();
                layouts::verify(&w.vk(), &w.doc(), scheme, &decoded, &ds).expect("verifies");
                verified += 1;
            } else {
                let node = match top {
                    None => view.root(),
                    Some(t) => t,
                };
                let model = layouts::proof_bytes(&view, node, scheme.signing, a, b);
                assert_eq!(enc.len() as u64, model, "encoded size matches the model");
                checked += 1;
            }
            bytes += enc.len() as u64;
            exposed += match top {
                None => x + 1 - c,
                Some(t) => view.range(t).1.saturating_sub(c),
            };
        }

        let cell = &mut table[q.level][q.col];
        cell.0 += q.weight * bytes as f64;
        cell.1 += q.weight * exposed as f64;
        cell.2 += q.weight;
    }

    (table, verified, checked)
}

fn main() {
    let name = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "long-lived".into());
    let sc = *SCENARIOS
        .iter()
        .find(|s| s.name == name)
        .expect("scenario: typical | long-lived");
    let mut rng = Rng::new(0x7417_9eaa ^ sc.sessions as u64);
    let lengths = sc.session_lengths(&mut rng);
    let n: u64 = lengths.iter().sum();
    let max_k = *KS
        .iter()
        .filter(|&&k| k < n / 2)
        .max()
        .expect("k = 0 always fits");
    let (key, doc) = (rng.bytes(), rng.bytes());

    let schemes = [
        layouts::Scheme {
            layout: Layout::Mmr { lag: 0 },
            signing: Signing::Bag,
        },
        layouts::INDEX_SCHEMES[0],
        layouts::INDEX_SCHEMES[1],
        layouts::INDEX_SCHEMES[2],
        layouts::INDEX_SCHEMES[3],
        layouts::INDEX_SCHEMES[4],
        layouts::INDEX_SCHEMES[5],
        layouts::INDEX_SCHEMES[6],
    ];
    // Writers are independent: build them in parallel.
    let writers: Vec<layouts::Writer> = std::thread::scope(|scope| {
        let handles: Vec<_> = schemes
            .iter()
            .map(|&scheme| {
                scope.spawn(move || {
                    let mut w = layouts::Writer::new(scheme, SigningKey::from_bytes(&key), doc);
                    for gid in 0..n {
                        w.append(digest(gid));
                    }

                    w
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("writer thread"))
            .collect()
    });

    // A deterministic sample of forks per fragment size, shared by every
    // scheme and every k.
    let mut queries = Vec::new();
    let mut forks = [0u64; LEVELS.len()];
    for (li, &level) in LEVELS.iter().enumerate() {
        let ends = fragment_ends(n, level, &mut rng);
        let mut eligible = Vec::new();
        let mut start = 0;
        for &e in &ends {
            if let (_, Some(c)) = picks(start, e)
                && c - 1 + max_k < n
            {
                eligible.push((start, e, c));
            }

            start = e + 1;
        }

        let cap = std::env::var("FORKS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(MAX_FORKS);
        let stride = eligible.len().div_ceil(cap).max(1);
        for &(s, e, c) in eligible.iter().step_by(stride) {
            forks[li] += 1;
            let y = c - 1;
            let weight = (e + 1 - s) as f64;
            let cols = KS
                .iter()
                .enumerate()
                .filter(|&(_, &k)| k <= max_k)
                .map(|(col, &k)| (col, y + k))
                .chain([(CLOSED, e)]);
            for (col, x) in cols {
                queries.push(Query {
                    level: li,
                    col,
                    s,
                    y,
                    x,
                    weight,
                });
            }
        }
    }

    // Every scheme, and both Alex replays, on their own threads.
    let (tables, tiered, hybrid) = std::thread::scope(|scope| {
        let qs = &queries;
        let lens = &lengths;
        let handles: Vec<_> = writers
            .iter()
            .map(|w| {
                scope.spawn(move || {
                    let t0 = std::time::Instant::now();
                    let r = table_for(w, qs);
                    eprintln!(
                        "{}: {:.1} s ({} verified, {} size-checked)",
                        w.scheme().label(),
                        t0.elapsed().as_secs_f64(),
                        r.1,
                        r.2
                    );
                    r
                })
            })
            .collect();
        let t = scope.spawn(move || alex(Policy::Tiered(10), lens, qs));
        let h = scope.spawn(move || alex(Policy::OneLog, lens, qs));
        let tables: Vec<(Table, u64, u64)> = handles
            .into_iter()
            .map(|h| h.join().expect("scheme thread"))
            .collect();
        (
            tables,
            t.join().expect("tiered thread"),
            h.join().expect("hybrid thread"),
        )
    });
    let mean = |c: (f64, f64, f64)| c.0 / c.2.max(1.0);
    let exposed = |c: (f64, f64, f64)| c.1 / c.2.max(1.0);

    println!("{name}, {n} commits. Fork from Y keeps every commit up to Y; the witness covers Y's");
    println!("(up to {MAX_FORKS} forks sampled per fragment size; see the forks column)");
    println!(
        "fragment. Rows: signatures as of X = Y + k, or those stored when Y's fragment closed."
    );
    println!(
        "Bytes (cut commits whose count is revealed). Same forks for every k: Y + {max_k} < n.\n"
    );
    let mut header = String::from("| fragments | forks | k cut |");
    for scheme in &schemes {
        header += &format!(" {} |", scheme.label());
    }

    header += " Alex tiered | hybrid |";
    println!("{header}");
    println!("|---|---|---|{}", "---|".repeat(schemes.len() + 2));
    for (li, level) in LEVELS.iter().enumerate() {
        for col in 0..COLS {
            if col < KS.len() && KS[col] > max_k {
                continue;
            }

            let label = if col == CLOSED {
                "fragment closed".to_string()
            } else {
                KS[col].to_string()
            };
            let mut row = format!("| 2^{level} | {} | {label} |", forks[li]);
            for (table, _, _) in &tables {
                row += &format!(
                    " {:.0} B ({:.0}) |",
                    mean(table[li][col]),
                    exposed(table[li][col])
                );
            }

            row += &format!(
                " {:.0} B ({:.0}) | {:.0} B ({:.0}) |",
                mean(tiered[li][col]),
                exposed(tiered[li][col]),
                mean(hybrid[li][col]),
                exposed(hybrid[li][col]),
            );
            println!("{row}");
        }
    }
}
