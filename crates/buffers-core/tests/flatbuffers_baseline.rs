//! The FlatBuffers target against the recorded protoc runs of v0.2.4: every run
//! must equal the baseline below its file header, with none left out.
#![allow(unused_imports)]

include!("targetkit/root.rs");

/// Renders every recorded run of the target and compares it with the baseline.
#[test]
fn every_recorded_run_is_the_baseline() {
    let report = targetkit::compare_target("flatbuffers");
    assert_eq!(report.runs.len(), 40, "runs compared");
    assert!(
        report.runs.iter().any(|r| r.rendered),
        "no run reached the target"
    );
    assert!(report.different().is_empty(), "{}", report.text());
    eprintln!("{}", report.text());
}
