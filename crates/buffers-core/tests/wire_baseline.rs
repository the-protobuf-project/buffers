//! The Wire target against the recorded runs of the Go plugin: every file below
//! its header, the warnings, the errors and the lock, with no run left out.

#![allow(unused_imports)] // the kit re-exports more than one test uses
include!("targetkit/root.rs");

#[test]
fn every_recorded_run_of_wire_is_the_same() {
    let report = targetkit::compare_target("wire");
    assert_eq!(report.runs.len(), 30, "{}", report.text());
    assert!(report.different().is_empty(), "{}", report.text());
}
