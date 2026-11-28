//! Run every workload against both designs and print the comparison.
//!
//! ```sh
//! cargo run --release --bin report -- [out.json]
//! COMPARE_ONLY=typical cargo run --release --bin report
//! ```

use std::{collections::BTreeMap, fs, time::Instant};

use twinpeaks_compare::{
    alex::{Model, Policy},
    concrete::fork_plan,
    cost::Material,
    index::View,
    interval::IntervalSet,
    layouts::{self, Signing, proof_bytes},
    rng::Rng,
    single_root,
    workload::{SCENARIOS, Scenario, fragment_ends},
};

/// Fragment levels: fragments average `2^level` commits.
const LEVELS: [u32; 3] = [4, 8, 12];
const KS_BACK: [u64; 8] = [0, 1, 2, 3, 10, 100, 1_000, 10_000];
const FORK_MISSING: [u64; 5] = [1, 10, 100, 1_000, 10_000];

const SCHEMES: [Scheme; 15] = [
    Scheme::Alex(Policy::None),
    Scheme::Alex(Policy::Tiered(8)),
    Scheme::Alex(Policy::Tiered(10)),
    Scheme::Alex(Policy::Full),
    Scheme::Alex(Policy::OneLog),
    Scheme::SingleRoot(0),
    Scheme::SingleRoot(1),
    Scheme::SingleRoot(2),
    Scheme::Generic(layouts::INDEX_SCHEMES[0]),
    Scheme::Generic(layouts::INDEX_SCHEMES[1]),
    Scheme::Generic(layouts::INDEX_SCHEMES[2]),
    Scheme::Generic(layouts::INDEX_SCHEMES[3]),
    Scheme::Generic(layouts::INDEX_SCHEMES[4]),
    Scheme::Generic(layouts::INDEX_SCHEMES[5]),
    Scheme::Generic(layouts::INDEX_SCHEMES[6]),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Scheme {
    Alex(Policy),
    /// With this lag (default 0; the spike proposed 2).
    SingleRoot(u64),
    /// Any index and signing, through the generic engine (skew lists).
    Generic(layouts::Scheme),
}

impl Scheme {
    fn label(&self) -> String {
        match self {
            Self::Alex(p) => p.label(),
            Self::SingleRoot(0) => "single root".into(),
            Self::SingleRoot(lag) => format!("single root, lag {lag}"),
            Self::Generic(g) => g.label(),
        }
    }
}

/// One run of one scheme on one session draw. Byte counts are framed.
#[derive(Clone, Debug, Default, serde::Serialize)]
struct RunResult {
    commits: f64,
    sessions: f64,
    holder_state: f64,
    holder_sequences: f64,
    sigs_per_commit: f64,
    resalts_per_commit: f64,
    update_per_commit: f64,
    update_elided_per_commit: f64,
    /// Fragment level → proof bytes per commit stored with fragments.
    fragment_bytes_per_commit: BTreeMap<u32, f64>,
    fragment_sigs_per_fragment: BTreeMap<u32, f64>,
    /// k back → single-commit proof bytes.
    single: BTreeMap<u64, f64>,
    /// Missing commits → fork witness bytes.
    fork: BTreeMap<u64, f64>,
    /// Missing commits → how many missing commits the witness reveals the count of.
    fork_exposed: BTreeMap<u64, f64>,
    /// Fragment level → witnesses given stored fragment proofs (length-weighted).
    frag: BTreeMap<u32, FragWitness>,
}

/// Witnesses when fragments already carry their proofs (Sedimentree).
#[derive(Clone, Copy, Debug, Default, serde::Serialize)]
struct FragWitness {
    /// A commit proved against its own fragment's stored σ / peaks.
    single: f64,
    single_max: f64,
    /// A fork cutting inside a fragment: the proof of its kept part. Fragments
    /// wholly kept reuse their stored proofs, so this is the whole witness.
    fork: f64,
    fork_max: f64,
    /// Commits cut from the straddling fragment whose count the witness reveals.
    fork_exposed: f64,
}

/// Length-weighted accumulator for [`FragWitness`].
#[derive(Clone, Copy, Debug, Default)]
struct FragAcc {
    w: f64,
    fork_w: f64,
    out: FragWitness,
}

impl FragAcc {
    fn add(&mut self, len: u64, single: Material, fork: Option<(Material, u64)>) {
        let l = len as f64;
        self.w += l;
        self.out.single += l * single.framed() as f64;
        self.out.single_max = self.out.single_max.max(single.framed() as f64);
        if let Some((f, exposed)) = fork {
            self.fork_w += l;
            self.out.fork += l * f.framed() as f64;
            self.out.fork_max = self.out.fork_max.max(f.framed() as f64);
            self.out.fork_exposed += l * exposed as f64;
        }
    }

    fn finish(self) -> FragWitness {
        FragWitness {
            single: self.out.single / self.w.max(1.0),
            single_max: self.out.single_max,
            fork: self.out.fork / self.fork_w.max(1.0),
            fork_max: self.out.fork_max,
            fork_exposed: self.out.fork_exposed / self.fork_w.max(1.0),
        }
    }
}

/// The commit to prove and the cut to make inside fragment `[s, e]`, the same
/// for every scheme: `(g, Some(c))` keeps `[s, c)` with `s < c <= e`.
fn picks(s: u64, e: u64) -> (u64, Option<u64>) {
    let mut rng = Rng::new(s.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ e);
    let len = e - s + 1;
    let g = s + rng.next_u64() % len;
    let c = (len >= 2).then(|| s + 1 + rng.next_u64() % (len - 1));
    (g, c)
}

fn run(
    sc: &Scenario,
    scheme: Scheme,
    lengths: &[u64],
    ends: &BTreeMap<u32, Vec<u64>>,
) -> RunResult {
    let n: u64 = lengths.iter().sum();
    let mut r = RunResult {
        commits: n as f64,
        sessions: lengths.len() as f64,
        ..Default::default()
    };

    // Fragment ends as a per-level cursor over commit indices.
    let mut next: BTreeMap<u32, (usize, u64, Material, u64, FragAcc)> = LEVELS
        .iter()
        .map(|&l| (l, (0, 0, Material::default(), 0, FragAcc::default())))
        .collect();
    let skip_level = |l: u32| sc.name == "bot" && l < 12;

    match scheme {
        Scheme::SingleRoot(lag) => {
            for (&l, ends) in ends {
                if skip_level(l) {
                    continue;
                }

                let mut start = 0;
                let mut total = Material::default();
                let mut acc = FragAcc::default();
                for &e in ends {
                    total += single_root::shape_lag(e + 1, start, e + 1, lag);
                    let (g, c) = picks(start, e);
                    acc.add(
                        e + 1 - start,
                        single_root::shape_lag(e + 1, g, g + 1, lag),
                        c.map(|c| (single_root::shape_lag(e + 1, start, c, lag), e + 1 - c)),
                    );
                    start = e + 1;
                }

                r.frag.insert(l, acc.finish());

                r.fragment_bytes_per_commit
                    .insert(l, total.framed() as f64 / n as f64);
                r.fragment_sigs_per_fragment.insert(l, 1.0);
            }

            r.holder_state = single_root::holder_state(n).framed() as f64;
            r.holder_sequences = 1.0;
            r.sigs_per_commit = 1.0;
            r.update_per_commit = single_root::commit_update().framed() as f64;
            r.update_elided_per_commit = r.update_per_commit;
            for k in KS_BACK.into_iter().filter(|&k| k < n) {
                let i = n - 1 - k;
                r.single
                    .insert(k, single_root::shape_lag(n, i, i + 1, lag).framed() as f64);
            }

            for k in FORK_MISSING.into_iter().filter(|&k| k < n) {
                r.fork
                    .insert(k, single_root::shape_lag(n, 0, n - k, lag).framed() as f64);
                r.fork_exposed.insert(k, k as f64);
            }
        }

        Scheme::Generic(g) => {
            // Byte counts as `Material` with everything in the header, so
            // `framed()` returns them unchanged.
            let mat = |b: u64| Material {
                header: b,
                ..Material::default()
            };
            let plan_bytes = |n: u64, s: u64, c: u64| -> (u64, u64) {
                let view = View::new(g.layout, n);
                fork_plan(g, n, s, c)
                    .into_iter()
                    .map(|(top, a, b)| match top {
                        None => (proof_bytes(&view, view.root(), Signing::Bag, a, b), n - c),
                        Some(t) => (
                            proof_bytes(&view, t, Signing::PerTop, a, b),
                            view.range(t).1.saturating_sub(c),
                        ),
                    })
                    .fold((0, 0), |(b, x), (b2, x2)| (b + b2, x + x2))
            };
            for (&l, ends) in ends {
                if skip_level(l) {
                    continue;
                }

                let (mut start, mut total, mut sigs) = (0, 0u64, 0u64);
                let mut acc = FragAcc::default();
                for &e in ends {
                    let (b, s) = layouts::range_bytes(g, e + 1, start, e + 1);
                    total += b;
                    sigs += s;
                    let (gg, c) = picks(start, e);
                    acc.add(
                        e + 1 - start,
                        mat(layouts::range_bytes(g, e + 1, gg, gg + 1).0),
                        c.map(|c| {
                            let (b, x) = plan_bytes(e + 1, start, c);
                            (mat(b), x)
                        }),
                    );
                    start = e + 1;
                }

                r.frag.insert(l, acc.finish());
                r.fragment_bytes_per_commit
                    .insert(l, total as f64 / n as f64);
                r.fragment_sigs_per_fragment
                    .insert(l, sigs as f64 / ends.len().max(1) as f64);
            }

            r.holder_state = layouts::holder_state(g, n) as f64;
            r.holder_sequences = 1.0;
            r.sigs_per_commit = 1.0;
            r.update_per_commit = layouts::commit_update(g) as f64;
            r.update_elided_per_commit = r.update_per_commit;
            for k in KS_BACK.into_iter().filter(|&k| k < n) {
                let i = n - 1 - k;
                r.single
                    .insert(k, layouts::range_bytes(g, n, i, i + 1).0 as f64);
            }

            for k in FORK_MISSING.into_iter().filter(|&k| k < n) {
                let (b, x) = plan_bytes(n, 0, n - k);
                r.fork.insert(k, b as f64);
                r.fork_exposed.insert(k, x as f64);
            }
        }

        Scheme::Alex(policy) => {
            let mut m = Model::new(policy);
            for &len in lengths {
                m.new_session();
                for _ in 0..len {
                    m.commit();
                    let gid = m.commits() - 1;
                    for (&l, (cursor, start, total, frags, acc)) in next.iter_mut() {
                        if skip_level(l) || ends[&l].get(*cursor) != Some(&gid) {
                            continue;
                        }

                        let target = IntervalSet::single(*start, gid + 1);
                        let c = m.cover(&target, true, None);
                        *total += c.material;
                        let (g, cut) = picks(*start, gid);
                        let fork = cut.map(|cut| {
                            let cut_set = IntervalSet::single(cut, u64::MAX);
                            let kept = IntervalSet::single(*start, cut);
                            let f = m.cover(&kept, false, Some(&cut_set));
                            (f.material, f.exposed)
                        });
                        acc.add(gid + 1 - *start, m.single(g), fork);
                        *frags += 1;
                        *start = gid + 1;
                        *cursor += 1;
                    }
                }
            }

            for (&l, (_, _, total, frags, acc)) in &next {
                if skip_level(l) {
                    continue;
                }

                r.frag.insert(l, acc.finish());
                r.fragment_bytes_per_commit
                    .insert(l, total.framed() as f64 / n as f64);
                r.fragment_sigs_per_fragment
                    .insert(l, total.sigs as f64 / (*frags).max(1) as f64);
            }

            let state = m.holder_state();
            r.holder_state = state.material.framed() as f64;
            r.holder_sequences = state.sequences as f64;
            let t = m.totals;
            r.sigs_per_commit = t.sigs as f64 / t.commits as f64;
            r.resalts_per_commit = t.adopted as f64 / t.commits as f64;
            r.update_per_commit = t.update.framed() as f64 / t.commits as f64;
            r.update_elided_per_commit = t.update_elided.framed() as f64 / t.commits as f64;
            for k in KS_BACK.into_iter().filter(|&k| k < n) {
                r.single.insert(k, m.single(n - 1 - k).framed() as f64);
            }

            for k in FORK_MISSING.into_iter().filter(|&k| k < n) {
                let f = m.fork(n - k);
                r.fork.insert(k, f.material.framed() as f64);
                r.fork_exposed.insert(k, f.hidden as f64);
            }
        }
    }

    r
}

fn mean(rs: &[RunResult]) -> RunResult {
    let c = rs.len() as f64;
    let avg = |f: &dyn Fn(&RunResult) -> f64| rs.iter().map(f).sum::<f64>() / c;
    let avg_map = |f: &dyn Fn(&RunResult) -> &BTreeMap<u64, f64>| {
        let keys: Vec<u64> = f(&rs[0]).keys().copied().collect();
        keys.into_iter()
            .map(|k| (k, rs.iter().map(|r| f(r)[&k]).sum::<f64>() / c))
            .collect()
    };
    let avg_map32 = |f: &dyn Fn(&RunResult) -> &BTreeMap<u32, f64>| {
        let keys: Vec<u32> = f(&rs[0]).keys().copied().collect();
        keys.into_iter()
            .map(|k| (k, rs.iter().map(|r| f(r)[&k]).sum::<f64>() / c))
            .collect()
    };
    RunResult {
        commits: avg(&|r| r.commits),
        sessions: avg(&|r| r.sessions),
        holder_state: avg(&|r| r.holder_state),
        holder_sequences: avg(&|r| r.holder_sequences),
        sigs_per_commit: avg(&|r| r.sigs_per_commit),
        resalts_per_commit: avg(&|r| r.resalts_per_commit),
        update_per_commit: avg(&|r| r.update_per_commit),
        update_elided_per_commit: avg(&|r| r.update_elided_per_commit),
        fragment_bytes_per_commit: avg_map32(&|r| &r.fragment_bytes_per_commit),
        fragment_sigs_per_fragment: avg_map32(&|r| &r.fragment_sigs_per_fragment),
        single: avg_map(&|r| &r.single),
        fork: avg_map(&|r| &r.fork),
        fork_exposed: avg_map(&|r| &r.fork_exposed),
        frag: rs[0]
            .frag
            .keys()
            .map(|&l| {
                let f = |g: &dyn Fn(&FragWitness) -> f64| {
                    rs.iter().map(|r| g(&r.frag[&l])).sum::<f64>() / c
                };
                let w = FragWitness {
                    single: f(&|x| x.single),
                    single_max: f(&|x| x.single_max),
                    fork: f(&|x| x.fork),
                    fork_max: f(&|x| x.fork_max),
                    fork_exposed: f(&|x| x.fork_exposed),
                };
                (l, w)
            })
            .collect(),
    }
}

fn bytes(x: f64) -> String {
    if x >= 10_240.0 {
        format!("{:.0} KB", x / 1024.0)
    } else if x >= 1024.0 {
        format!("{:.1} KB", x / 1024.0)
    } else {
        format!("{x:.0} B")
    }
}

fn table(title: &str, cols: &[String], rows: &[(String, Vec<String>)]) {
    println!("\n### {title}\n");
    println!("| | {} |", cols.join(" | "));
    println!("|---|{}", "---|".repeat(cols.len()));
    for (label, cells) in rows {
        println!("| {label} | {} |", cells.join(" | "));
    }
}

fn main() {
    let out_path = std::env::args().nth(1);
    let mut all: BTreeMap<String, BTreeMap<String, RunResult>> = BTreeMap::new();
    let only = std::env::var("COMPARE_ONLY").ok();
    for sc in SCENARIOS
        .iter()
        .filter(|s| only.as_deref().is_none_or(|o| o == s.name))
    {
        let t0 = Instant::now();
        let mut per_scheme: BTreeMap<String, Vec<RunResult>> = BTreeMap::new();
        for run_idx in 0..sc.runs {
            let mut rng = Rng::new(0x7417_9eaa ^ ((run_idx as u64) << 32) ^ sc.sessions as u64);
            let lengths = sc.session_lengths(&mut rng);
            let n: u64 = lengths.iter().sum();
            let ends: BTreeMap<u32, Vec<u64>> = LEVELS
                .iter()
                .map(|&l| (l, fragment_ends(n, l, &mut rng)))
                .collect();
            for scheme in SCHEMES {
                per_scheme
                    .entry(scheme.label())
                    .or_default()
                    .push(run(sc, scheme, &lengths, &ends));
            }
        }

        eprintln!("{}: {:.1} s", sc.name, t0.elapsed().as_secs_f64());
        all.insert(
            sc.name.to_string(),
            per_scheme.into_iter().map(|(k, v)| (k, mean(&v))).collect(),
        );
    }

    let schemes: Vec<String> = SCHEMES.iter().map(Scheme::label).collect();
    for (name, res) in &all {
        let any = res.values().next().expect("schemes");
        println!(
            "\n## {name}: {:.0} commits, {:.0} sessions (mean of runs)",
            any.commits, any.sessions
        );
        let row = |label: &str, f: &dyn Fn(&RunResult) -> String| {
            (
                label.to_string(),
                schemes.iter().map(|s| f(&res[s])).collect(),
            )
        };
        let mut rows = vec![
            row("holder state", &|r| bytes(r.holder_state)),
            row("sequences in state", &|r| {
                format!("{:.1}", r.holder_sequences)
            }),
            row("update per commit", &|r| bytes(r.update_per_commit)),
            row("… without sibling hashes", &|r| {
                bytes(r.update_elided_per_commit)
            }),
            row("signatures per commit", &|r| {
                format!("{:.2}", r.sigs_per_commit)
            }),
            row("re-salts per commit", &|r| {
                format!("{:.2}", r.resalts_per_commit)
            }),
        ];
        for &l in &LEVELS {
            if any.fragment_bytes_per_commit.contains_key(&l) {
                rows.push(row(&format!("fragment proofs per commit, 2^{l}"), &|r| {
                    format!("{:.1} B", r.fragment_bytes_per_commit[&l])
                }));
                rows.push(row(&format!("σ per fragment, 2^{l}"), &|r| {
                    format!("{:.2}", r.fragment_sigs_per_fragment[&l])
                }));
            }
        }

        for &l in any.frag.keys() {
            rows.push(row(&format!("via fragment σ, 2^{l}: one commit"), &|r| {
                format!(
                    "{} (max {})",
                    bytes(r.frag[&l].single),
                    bytes(r.frag[&l].single_max)
                )
            }));
            rows.push(row(
                &format!("via fragment σ, 2^{l}: fork witness"),
                &|r| {
                    format!(
                        "{} (max {})",
                        bytes(r.frag[&l].fork),
                        bytes(r.frag[&l].fork_max)
                    )
                },
            ));
            rows.push(row(
                &format!("via fragment σ, 2^{l}: cut count exposed"),
                &|r| format!("{:.0}", r.frag[&l].fork_exposed),
            ));
        }

        for &k in any.single.keys() {
            rows.push(row(&format!("single proof, {k} back"), &|r| {
                bytes(r.single[&k])
            }));
        }

        for &k in any.fork.keys() {
            rows.push(row(&format!("fork witness, {k} missing"), &|r| {
                bytes(r.fork[&k])
            }));
            rows.push(row(&format!("… missing count exposed, {k}"), &|r| {
                format!("{:.0}", r.fork_exposed[&k])
            }));
        }

        table(name, &schemes, &rows);
    }

    if let Some(path) = out_path {
        fs::write(
            &path,
            serde_json::to_string_pretty(&all).expect("serializable"),
        )
        .expect("write report JSON");
        eprintln!("wrote {path}");
    }
}
