//! The Thrift target against the recorded baseline: every recorded run of host
//! protoc whose last `target=` is thrift, compared file by file below the header,
//! with its stderr, its exit status and its lock.

// The kit re-exports more than one target's test needs.
#![allow(unused_imports)]

include!("targetkit/root.rs");

/// The runs of host protoc the baseline records for thrift.
const RUNS: usize = 30;

#[test]
fn every_recorded_thrift_run_is_reproduced_byte_for_byte() {
    assert_eq!(targetkit::runs_of("thrift").len(), RUNS);
    let report = targetkit::compare_target("thrift");
    assert_eq!(report.runs.len(), RUNS, "a run was left out");
    assert!(report.different().is_empty(), "{}", report.text());
    eprintln!("{}", report.text());
}
