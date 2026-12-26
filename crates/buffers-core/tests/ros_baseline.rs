//! The ROS target against the recorded runs of the Go plugin: every file below
//! its header, the warnings, the errors and the lock, with no run left out.
//!
//! The run of ros-collide, where the Go plugin handed the same file name back
//! twice and protoc refused it, is equal too: the plugin hands both files back
//! as Go did (dupes.rs). The list of runs that may differ is empty and stays a
//! list so that a difference is named and checked to be one of stderr only.

#![allow(unused_imports)] // the kit re-exports more than one test uses
include!("targetkit/root.rs");

use targetkit::compare_target;

/// The runs that differ from the baseline, as `case/run`, waiting for the user.
const PENDING: [&str; 0] = [];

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
