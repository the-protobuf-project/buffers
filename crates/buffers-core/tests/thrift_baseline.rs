//! The Thrift target against the recorded baseline: every recorded run of host
//! protoc whose last `target=` is thrift, compared file by file below the header,
//! with its stderr, its exit status and its lock.
//!
//! A run listed in `testdata/accepted-differences.tsv` as `thrift-order` must
//! differ from the recording in the order of the declarations of its .thrift
//! files, and in nothing else.

// The kit re-exports more than one target's test needs.
#![allow(unused_imports)]

include!("targetkit/root.rs");

#[path = "thrift_baseline/accepted.rs"]
mod accepted;
#[path = "thrift_baseline/decls.rs"]
mod decls;

/// The runs of host protoc the baseline records for thrift.
const RUNS: usize = 30;

#[test]
fn every_recorded_thrift_run_is_reproduced_apart_from_the_accepted_order() {
    let runs = targetkit::runs_of("thrift");
    assert_eq!(runs.len(), RUNS);
    let list = accepted::read();
    accepted::check_names(&list);
    let mut bad = Vec::new();
    for r in &runs {
        let id = format!("{}/{}", r.case, r.name);
        bad.extend(accepted::check_run(r, list.iter().any(|a| a == &id)));
    }
    assert!(
        bad.is_empty(),
        "thrift: {} problem(s)\n{}",
        bad.len(),
        bad.join("\n")
    );
}
