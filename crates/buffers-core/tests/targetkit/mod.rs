//! The test kit of the targets: one call, `check_target("ros")`, compares a
//! target with the baseline.
//!
//! For every run of host protoc in `testdata/_baseline/cases/*/runs` whose last
//! `target=` names the target, the kit lays out the work directory the baseline
//! run had (the protos, the files of the case and of the run, the ledger it
//! started from), has kiln compile the protos, and runs the plugin's shell on
//! that request with the target in its seam. What protoc shows of that run is
//! compared with `expected/CASE/RUN`: the exit status, stderr, the set of files
//! and each file below its header block, and `lock.after`. A run that the Go
//! plugin refused is compared on its error. A run that cannot be set up fails
//! the test; nothing is skipped.
//!
//! The runs of the baseline that it does not compare are said so: protoc's own
//! warnings about the protos (lines `proto/...: warning: ...`) are left out of
//! the recorded stderr, because the kit does not run protoc.
//!
//! A test file includes the kit with `include!("targetkit/root.rs");`.
#![allow(dead_code)]

mod actual;
mod compare;
mod expected;
mod protoc;
mod runs;
mod targetcheck;
mod work;

pub use compare::{Observed, compare, strip_header};
pub use protoc::{Shown, show};
pub use runs::{Run, all_runs};
pub use work::{prepare, request};
pub use expected::expected;
pub use runs::{counts, runs_of};
pub use targetcheck::check_runs;

/// How one run compared.
#[derive(Debug)]
pub struct RunReport {
    /// The case.
    pub case: String,
    /// The run.
    pub run: String,
    /// What differs from the baseline, one entry each; empty when the run is the same.
    pub differences: Vec<String>,
    /// Whether the run got as far as the target.
    pub rendered: bool,
    /// What the run printed on stderr.
    pub stderr: String,
}

/// The result of comparing every run of a target.
#[derive(Debug)]
pub struct Report {
    /// The target.
    pub target: String,
    /// Every run compared, in the order of the baseline.
    pub runs: Vec<RunReport>,
}

impl Report {
    /// The runs that differ from the baseline.
    pub fn different(&self) -> Vec<&RunReport> {
        self.runs.iter().filter(|r| !r.differences.is_empty()).collect()
    }

    /// The report as text: the count of runs, and each difference with its case, run and file.
    pub fn text(&self) -> String {
        let bad = self.different();
        let mut out = format!(
            "{}: {} runs compared, {} differ\n",
            self.target,
            self.runs.len(),
            bad.len()
        );
        for r in bad {
            for d in &r.differences {
                out += &format!("  {}/{}: {d}\n", r.case, r.run);
            }
        }
        out
    }
}

/// Compares every run of host protoc of a target with the baseline and says
/// what differs. It fails when a run cannot be set up, or when the baseline has
/// no run for the target.
pub fn compare_target(name: &str) -> Report {
    let runs = runs_of(name);
    assert!(!runs.is_empty(), "the baseline has no run of host protoc for {name}");
    let runs = runs
        .iter()
        .map(|r| {
            let ran = actual::run_one(name, r);
            RunReport {
                case: r.case.clone(),
                run: r.name.clone(),
                differences: compare(&expected(r), &ran.observed),
                rendered: ran.rendered,
                stderr: ran.observed.stderr,
            }
        })
        .collect();
    Report {
        target: name.into(),
        runs,
    }
}

/// Compares a target with the baseline and fails, naming every difference, when
/// one run differs. The count of runs compared is in the text of the failure and
/// in the report of the passing run's `compare_target`.
pub fn check_target(name: &str) {
    let report = compare_target(name);
    assert!(report.different().is_empty(), "{}", report.text());
    eprintln!("{}", report.text());
}
