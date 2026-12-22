//! Deterministic Tier 1 synthetic benchmark & neutral recording exporter for DangoFBT.
//!
//! Examples:
//! - Default Tier 1 suite (solver + engine layers):
//!   `cargo run --release -p dangofbt-host --example solver_bench`
//! - Save baseline JSON:
//!   `cargo run --release -p dangofbt-host --example solver_bench -- --save-json baseline.json`
//! - Compare candidate vs baseline (enforces 10% per-scenario regression gate):
//!   `cargo run --release -p dangofbt-host --example solver_bench -- --compare baseline.json candidate.json`
//! - Export solver-independent neutral inputs from a `.dangofbt_rec` recording:
//!   `cargo run --release -p dangofbt-host --example solver_bench -- --export-rec take.dangofbt_rec inputs.jsonl`

#[path = "solver_bench/engine_replay.rs"]
mod engine_replay;
#[path = "solver_bench/metrics.rs"]
mod metrics;
#[path = "solver_bench/perturb.rs"]
mod perturb;
#[path = "solver_bench/scenarios.rs"]
mod scenarios;

use std::env;
use std::fs::{self, File};
use std::io::BufWriter;
use std::path::Path;
use std::process;

use dangofbt_host::recording::TakePlayer;
use dangofbt_solver::SkeletonOptions;
use serde_json::{Value, json};

use crate::engine_replay::{run_engine_layer, run_solver_layer};
use crate::metrics::{REPORT_VERSION, RunMetrics, compare_reports, run_oracle_self_test};
use crate::perturb::{PerturbProfile, RigKind};
use crate::scenarios::{ScenarioId, generate_scenario};

const DEFAULT_SEED: u64 = 0xD460_FB70_0000_0001;

fn print_usage() {
    eprintln!(
        "Usage: solver_bench [OPTIONS]\n\
         Options:\n\
         \x20 --all                       Run full rig x perturb matrix\n\
         \x20 --long                      Use 60 s stand_bias_soak duration\n\
         \x20 --scenario <name>           Filter to a single scenario\n\
         \x20 --rig <rig8|rig6|rig5_chest|rig5_hip>\n\
         \x20 --perturb <clean|realistic|adversarial>\n\
         \x20 --seed <u64>                PRNG seed (default {DEFAULT_SEED:#x})\n\
         \x20 --save-json <path>          Write machine-readable scorecard JSON\n\
         \x20 --compare <base> <cand>     Compare two JSON scorecards with strict 10% gate\n\
         \x20 --self-test                 Run oracle self-tests (perfect/locked/overslide + GT closure)\n\
         \x20 --export-rec <in> <out>     Export solver-independent inputs from .dangofbt_rec"
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut full_matrix = false;
    let mut long_soak = false;
    let mut seed = DEFAULT_SEED;
    let mut scenario_filter: Option<ScenarioId> = None;
    let mut rig_filter: Option<RigKind> = None;
    let mut perturb_filter: Option<PerturbProfile> = None;
    let mut save_json: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_usage();
                return;
            }
            "--all" => full_matrix = true,
            "--long" => long_soak = true,
            "--seed" => {
                i += 1;
                let raw = args.get(i).expect("--seed requires a value");
                seed = if let Some(hex) = raw.strip_prefix("0x") {
                    u64::from_str_radix(hex, 16).expect("invalid hex seed")
                } else {
                    raw.parse().expect("invalid seed")
                };
            }
            "--scenario" => {
                i += 1;
                let name = args.get(i).expect("--scenario requires a name");
                scenario_filter = Some(
                    ScenarioId::from_name(name)
                        .unwrap_or_else(|| panic!("unknown scenario: {name}")),
                );
            }
            "--rig" => {
                i += 1;
                let name = args.get(i).expect("--rig requires a name");
                rig_filter =
                    Some(RigKind::from_name(name).unwrap_or_else(|| panic!("unknown rig: {name}")));
            }
            "--perturb" => {
                i += 1;
                let name = args.get(i).expect("--perturb requires a profile");
                perturb_filter = Some(
                    PerturbProfile::from_name(name)
                        .unwrap_or_else(|| panic!("unknown perturb profile: {name}")),
                );
            }
            "--save-json" => {
                i += 1;
                save_json = Some(args.get(i).expect("--save-json requires a path").clone());
            }
            "--compare" => {
                let base_path = args.get(i + 1).expect("--compare requires <base> <cand>");
                let cand_path = args.get(i + 2).expect("--compare requires <base> <cand>");
                let base: Value = serde_json::from_str(
                    &fs::read_to_string(base_path).expect("read baseline json"),
                )
                .expect("parse baseline json");
                let cand: Value = serde_json::from_str(
                    &fs::read_to_string(cand_path).expect("read candidate json"),
                )
                .expect("parse candidate json");
                match compare_reports(&base, &cand) {
                    Ok(report) => {
                        print!("{report}");
                        return;
                    }
                    Err(report) => {
                        eprint!("{report}");
                        process::exit(1);
                    }
                }
            }
            "--self-test" => match run_oracle_self_test() {
                Ok(()) => {
                    println!("ORACLE SELF-TEST: PASS (perfect/locked/overslide + GT FK closure)");
                    return;
                }
                Err(err) => {
                    eprintln!("ORACLE SELF-TEST FAILED: {err}");
                    process::exit(1);
                }
            },
            "--export-rec" => {
                let in_path = args.get(i + 1).expect("--export-rec requires <in> <out>");
                let out_path = args.get(i + 2).expect("--export-rec requires <in> <out>");
                let out = BufWriter::new(
                    File::create_new(out_path)
                        .expect("create new export file (refusing to overwrite existing file)"),
                );
                match TakePlayer::export_neutral_inputs(Path::new(in_path), out) {
                    Ok(count) => {
                        println!("Exported {count} neutral input events to {out_path}");
                        return;
                    }
                    Err(err) => {
                        eprintln!("Export failed: {err}");
                        process::exit(1);
                    }
                }
            }
            other => {
                eprintln!("Unknown argument: {other}");
                print_usage();
                process::exit(2);
            }
        }
        i += 1;
    }

    let scenarios: Vec<ScenarioId> =
        scenario_filter.map_or_else(|| ScenarioId::ALL.to_vec(), |s| vec![s]);
    let rigs: Vec<RigKind> = rig_filter.map_or_else(
        || {
            if full_matrix {
                RigKind::ALL.to_vec()
            } else {
                vec![RigKind::Rig8, RigKind::Rig6, RigKind::Rig5Chest]
            }
        },
        |r| vec![r],
    );
    let profiles: Vec<PerturbProfile> = perturb_filter.map_or_else(
        || {
            if full_matrix {
                PerturbProfile::ALL.to_vec()
            } else {
                vec![PerturbProfile::Realistic, PerturbProfile::Adversarial]
            }
        },
        |p| vec![p],
    );

    let mut runs: Vec<RunMetrics> = Vec::new();
    let default_opts = SkeletonOptions::default();

    for &scenario_id in &scenarios {
        let data = generate_scenario(scenario_id, long_soak);
        for &rig in &rigs {
            for &profile in &profiles {
                if scenario_id == ScenarioId::TurnAndHeadingEngine {
                    // Run full Engine layer (TrackingCore + 50 Hz HeadingEstimator).
                    runs.push(run_engine_layer(&data, rig, profile, seed, true));
                } else {
                    runs.push(run_solver_layer(&data, rig, profile, seed, default_opts));
                }
            }
        }
        // Also run an Engine-layer cross-check on narrow_walk_roll (rig8 realistic).
        if scenario_id == ScenarioId::NarrowWalkRoll
            && rig_filter.is_none_or(|r| r == RigKind::Rig8)
            && perturb_filter.is_none_or(|p| p == PerturbProfile::Realistic)
        {
            runs.push(run_engine_layer(
                &data,
                RigKind::Rig8,
                PerturbProfile::Realistic,
                seed,
                true,
            ));
        }
    }

    print_table(&runs);

    if let Some(path) = save_json {
        let payload = json!({
            "version": REPORT_VERSION,
            "seed": seed,
            "long_soak": long_soak,
            "runs": runs.iter().map(RunMetrics::to_json).collect::<Vec<_>>(),
        });
        fs::write(&path, serde_json::to_string_pretty(&payload).unwrap())
            .expect("write json report");
        println!("\nSaved JSON report to {path}");
    }
}

fn fmt_opt(val: Option<f32>, unit: &str, width: usize) -> String {
    val.map_or_else(
        || format!("{:>width$}", "N/A"),
        |v| format!("{:>w$.1}{unit}", v, w = width.saturating_sub(unit.len())),
    )
}

fn print_table(runs: &[RunMetrics]) {
    println!(
        "{:<44} {:>8} {:>8} {:>8} {:>8} {:>7} {:>7} {:>7} {:>5} {:>7} {:>7}",
        "Run",
        "Slip95",
        "JumpMx",
        "LiftLg",
        "SldErr%",
        "Creep",
        "Pen95",
        "MPJPE",
        "Flips",
        "GS_FP%",
        "P95us"
    );
    println!("{}", "-".repeat(126));
    for r in runs {
        println!(
            "{:<44} {} {:>6.1}mm {} {} {} {:>5.1}mm {:>5.1}mm {:>5} {} {:>5.1}us",
            r.key(),
            fmt_opt(r.stance_slip_p95_mm, "mm", 8),
            r.single_frame_jump_max_mm,
            fmt_opt(r.lift_lag_mm, "mm", 8),
            fmt_opt(r.slide_err_pct, "%", 8),
            fmt_opt(r.static_creep_mm, "mm", 7),
            r.floor_pen_p95_mm,
            r.core_mpjpe_mm,
            r.knee_pole_flips,
            fmt_opt(r.game_support_fp_pct, "%", 7),
            r.tick_us_p95,
        );
    }
}
