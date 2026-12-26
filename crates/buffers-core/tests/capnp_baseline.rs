//! The Cap'n Proto target against the recorded runs of v0.2.4: every run of host
//! protoc whose last `target=` is capnp, compared file by file below the header.
//!
//! One run cannot be equal and is not the target's to fix: the ledger reader's
//! YAML error is worded by another library (docs/differences.md L1 and L2). It
//! is named here, must differ in stderr only, and the list must be the real set.

#![allow(unused_imports)] // the kit re-exports more than one test uses
include!("targetkit/root.rs");

use targetkit::compare_target;

/// The runs that differ from the baseline, as `case/run`, waiting for the user.
const PENDING: [&str; 1] = ["lockerr/lock-malformed"];

#[test]
fn every_recorded_run_is_the_same_but_the_pending_ones() {
    let report = compare_target("capnp");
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
        eprintln!("PENDING {}/{} (docs/differences.md L2)", r.case, r.run);
    }
    let left_out = report.runs.iter().filter(|r| !r.rendered).count();
    eprintln!(
        "capnp: {} runs compared, {} equal, {} pending, {} stopped before the target",
        report.runs.len(),
        report.runs.len() - differing.len(),
        differing.len(),
        left_out
    );
    assert_eq!(
        report.runs.len(),
        91,
        "the baseline has 91 runs of host protoc for capnp"
    );
}
