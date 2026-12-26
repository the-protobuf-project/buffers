//! The ROS target against the recorded runs of the Go plugin: every file below
//! its header, the warnings, the errors and the lock, with no run left out.
//!
//! One run cannot be equal and is not the target's to fix: the Go plugin handed
//! the same file name back twice and protoc refused it, while kiln-abi refuses
//! the second write itself, in another sentence (docs/differences.md). The
//! target still hands back both files, as Go did. The run is named here, must
//! differ in stderr only, and the list must be the real set.

#![allow(unused_imports)] // the kit re-exports more than one test uses
include!("targetkit/root.rs");

use targetkit::compare_target;

/// The runs that differ from the baseline, as `case/run`, waiting for the user.
const PENDING: [&str; 1] = ["ros-collide/protoc-ros"];

#[test]
fn every_recorded_run_is_the_same_but_the_pending_ones() {
    let report = compare_target("ros");
    let differing: Vec<String> = report
        .different()
        .iter()
        .map(|r| format!("{}/{}", r.case, r.run))
        .collect();
    let pending: Vec<String> = PENDING.iter().map(|s| s.to_string()).collect();
    assert_eq!(differing, pending, "{}", report.text());
    for r in report.different() {
        assert!(
            r.differences.iter().all(|d| d.starts_with("stderr:")),
            "{}/{} differs beyond stderr: {:?}",
            r.case,
            r.run,
            r.differences
        );
        eprintln!(
            "PENDING {}/{} (docs/differences.md, duplicate file names)",
            r.case, r.run
        );
    }
    eprintln!(
        "ros: {} runs compared, {} equal, {} pending",
        report.runs.len(),
        report.runs.len() - differing.len(),
        differing.len()
    );
    assert_eq!(report.runs.len(), 34, "{}", report.text());
}
