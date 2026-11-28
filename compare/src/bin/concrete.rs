//! Build, encode, decode and verify every fragment proof and witness with the
//! real implementations, and report encoded sizes.
//!
//! ```sh
//! cargo run --release --bin concrete -- [scenario] [runs] [out.json]
//! ```

use std::{collections::BTreeMap, fs, time::Instant};

use twinpeaks_compare::{
    alex::Policy,
    concrete::{Measured, mean, run_alex, run_layout, run_single_root},
    layouts,
    rng::Rng,
    workload::{SCENARIOS, fragment_ends},
};

const LEVELS: [u32; 3] = [4, 8, 12];

#[derive(Clone, Copy)]
enum Scheme {
    Alex(Policy),
    /// With this lag.
    SingleRoot(u64),
    /// Any index and signing, through the generic engine.
    Generic(layouts::Scheme),
}

const SCHEMES: [Scheme; 12] = [
    Scheme::Alex(Policy::None),
    Scheme::Alex(Policy::Tiered(10)),
    Scheme::Alex(Policy::OneLog),
    Scheme::SingleRoot(0),
    Scheme::SingleRoot(2),
    Scheme::Generic(layouts::INDEX_SCHEMES[0]),
    Scheme::Generic(layouts::INDEX_SCHEMES[1]),
    Scheme::Generic(layouts::INDEX_SCHEMES[2]),
    Scheme::Generic(layouts::INDEX_SCHEMES[3]),
    Scheme::Generic(layouts::INDEX_SCHEMES[4]),
    Scheme::Generic(layouts::INDEX_SCHEMES[5]),
    Scheme::Generic(layouts::INDEX_SCHEMES[6]),
];

/// The single-root column that extras and break-even are measured against.
const REFERENCE: &str = "single root";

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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let name = args.get(1).map_or("typical", String::as_str);
    let runs: usize = args.get(2).map_or(3, |r| r.parse().expect("runs"));
    let sc = SCENARIOS
        .iter()
        .find(|s| s.name == name)
        .expect("scenario: typical | long-lived | bot");

    let mut results: BTreeMap<u32, BTreeMap<String, Vec<Measured>>> = BTreeMap::new();
    let t0 = Instant::now();
    for run in 0..runs {
        let mut rng = Rng::new(0x7417_9eaa ^ ((run as u64) << 32) ^ sc.sessions as u64);
        let lengths = sc.session_lengths(&mut rng);
        let n: u64 = lengths.iter().sum();
        for &level in &LEVELS {
            let ends = fragment_ends(n, level, &mut rng);
            for scheme in SCHEMES {
                let mut keys = Rng::new(rng.next_u64());
                let m = match scheme {
                    Scheme::Alex(p) => run_alex(p, &lengths, &ends, &mut keys),
                    Scheme::SingleRoot(lag) => run_single_root(lag, &lengths, &ends, &mut keys),
                    Scheme::Generic(g) => run_layout(g, &lengths, &ends, &mut keys),
                };
                results
                    .entry(level)
                    .or_default()
                    .entry(scheme.label())
                    .or_default()
                    .push(m.finish());
            }
        }

        eprintln!("run {run}: {:.0} s", t0.elapsed().as_secs_f64());
    }

    let labels: Vec<String> = SCHEMES.iter().map(Scheme::label).collect();
    let mut json = BTreeMap::new();
    println!("## {name}: encoded sizes, {runs} runs\n");
    for (level, per) in &results {
        let ms: BTreeMap<&String, Measured> = per.iter().map(|(k, v)| (k, mean(v))).collect();
        let sr = &ms[&REFERENCE.to_string()];
        println!("### Fragments of about 2^{level} commits\n");
        println!("| | {} |", labels.join(" | "));
        println!("|---|{}", "---|".repeat(labels.len()));
        let row = |label: &str, f: &dyn Fn(&Measured) -> String| {
            let cells: Vec<String> = labels.iter().map(|l| f(&ms[l])).collect();
            println!("| {label} | {} |", cells.join(" | "));
        };
        let per_frag = |m: &Measured| m.fragment_bytes as f64 / m.fragments.max(1) as f64;
        row("stored proofs per fragment", &|m| {
            format!("{:.0} B", per_frag(m))
        });
        row("… σ per fragment", &|m| {
            format!("{:.2}", m.fragment_sigs as f64 / m.fragments.max(1) as f64)
        });
        let persisted = |m: &Measured| m.persisted_bytes as f64 / m.fragments.max(1) as f64;
        row("persisted per fragment (σ + openings)", &|m| {
            format!("{:.0} B", persisted(m))
        });
        row("… extra vs single root", &|m| {
            format!("{:+.0} B", persisted(m) - persisted(sr))
        });
        row(
            "… one-commit witnesses per fragment to break even",
            &|m| {
                let saved = sr.single_bytes - m.single_bytes;
                let extra = persisted(m) - persisted(sr);
                if saved > 0.0 && extra > 0.0 {
                    format!("{:.1}", extra / saved)
                } else {
                    "–".into()
                }
            },
        );
        row(
            "fragments rebuilt from commits + persisted, verified",
            &|m| format!("{} / {}", m.rebuilt, m.fragments),
        );
        row("one-commit witness", &|m| {
            format!("{:.0} B (max {} B)", m.single_bytes, m.single_max)
        });
        row("fork witness (straddling fragment)", &|m| {
            format!("{:.0} B (max {} B)", m.fork_bytes, m.fork_max)
        });
        row("… cut commits whose count is revealed", &|m| {
            format!("{:.0}", m.fork_exposed)
        });
        row("extra stored per fragment vs single root", &|m| {
            format!("{:+.0} B", per_frag(m) - per_frag(sr))
        });
        row("one-commit witnesses per fragment to break even", &|m| {
            let saved = sr.single_bytes - m.single_bytes;
            let extra = per_frag(m) - per_frag(sr);
            if saved > 0.0 && extra > 0.0 {
                format!("{:.1}", extra / saved)
            } else {
                "–".into()
            }
        });
        row("proofs built, decoded, verified", &|m| {
            m.verified.to_string()
        });
        row("model ≠ encoded size", &|m| {
            m.model_mismatches.to_string()
        });
        row("build / verify time", &|m| {
            format!(
                "{:.2} s / {:.2} s",
                m.build.as_secs_f64(),
                m.verify.as_secs_f64()
            )
        });
        println!();
        json.insert(
            level,
            ms.into_iter()
                .map(|(k, v)| (k.clone(), v))
                .collect::<BTreeMap<_, _>>(),
        );
    }

    if let Some(path) = args.get(3) {
        fs::write(
            path,
            serde_json::to_string_pretty(&json).expect("serializable"),
        )
        .expect("write JSON");
        eprintln!("wrote {path}");
    }
}
