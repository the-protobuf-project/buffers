//! The graph built with the ledger on and a strictness, against what the Go
//! tool printed and wrote for the same runs: the text of the schema problems,
//! the warnings in their order, and the ledger it recorded. A slot that comes out
//! different from Go is the worst error there is, so every protoc run of every
//! case is compared.

mod model;

use buffers_core::graph::Options;
use model::cases::{build_case, recorded};
use model::runs::{lock_of, runs};

/// The cases whose runs test the plugin's parameters and the reading of a
/// ledger file that is broken, which this package does not do: they are checked
/// where the parameters and the ledger are read.
const PLUGIN_LEVEL: [&str; 2] = ["badparams", "lockerr"];

/// What the Go tool printed, without the warnings of protoc itself about a
/// source file, which come before its own.
fn plugin_lines(stderr: &str) -> String {
    let own = |l: &&str| !(l.contains(".proto:") && l.contains(": warning:"));
    stderr
        .lines()
        .filter(own)
        .map(|l| format!("{l}\n"))
        .collect()
}

/// Whether the run failed in a target, after the graph was built: ros-collide
/// writes one .srv twice, which is the ROS target's error and not the graph's.
fn target_failed(stderr: &str) -> bool {
    !stderr.contains("schema problem(s):") && !stderr.starts_with("--buffers_out: strict:")
}

#[test]
fn every_recorded_run_agrees_on_errors_warnings_and_the_ledger() {
    let (mut compared, mut bad) = (0, Vec::new());
    for case in recorded("txt")
        .iter()
        .filter(|c| !PLUGIN_LEVEL.contains(&c.as_str()))
    {
        for run in runs(case) {
            let opts = Options {
                strict: run.strict.clone(),
                lock_path: lock_of(case),
            };
            let got = build_case(case, &opts);
            let tag = format!("{}/{}", run.case, run.name);
            compared += 1;
            match got {
                Err(e) if run.exit == 1 => {
                    let want = format!("--buffers_out: {e}\n");
                    if plugin_lines(&run.stderr) != want {
                        bad.push(format!(
                            "{tag}: stderr\n  want {:?}\n  got  {want:?}",
                            run.stderr
                        ));
                    }
                }
                Err(e) => bad.push(format!(
                    "{tag}: the build failed ({e}), the Go tool exited {}",
                    run.exit
                )),
                Ok(_) if run.exit != 0 && !target_failed(&run.stderr) => bad.push(format!(
                    "{tag}: the build passed, the Go tool exited {}",
                    run.exit
                )),
                Ok(_) if run.exit != 0 => {}
                Ok(s) => {
                    let warnings: String = s
                        .diags
                        .iter()
                        .map(|d| format!("protoc-gen-buffers: {}\n", d.render_warning()))
                        .collect();
                    if !plugin_lines(&run.stderr).starts_with(&warnings) {
                        bad.push(format!(
                            "{tag}: warnings\n  want {:?}\n  got  {warnings:?}",
                            run.stderr
                        ));
                    }
                    let after = run.lock_after.unwrap_or_default();
                    if after != s.lock.marshal() {
                        bad.push(format!("{tag}: the ledger differs"));
                    }
                }
            }
        }
    }
    assert!(compared > 100, "compared only {compared} runs");
    let heads: Vec<&str> = bad.iter().map(|b| b.lines().next().unwrap_or("")).collect();
    assert!(
        bad.is_empty(),
        "{} of {compared} runs differ:\n{}\n{}",
        bad.len(),
        heads.join("\n"),
        bad[..bad.len().min(3)].join("\n")
    );
}
