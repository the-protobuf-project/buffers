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

/// Makes kiln, which the kit starts to make each request, give the files built
/// into it (google/protobuf/struct.proto and the like) their comments, as protoc
/// does: the Go plugin copied the comments of those fields into the .srv files.
/// kiln reads its configuration from the working directory.
fn host_gives_builtin_comments() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("ros-host");
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    std::fs::write(dir.join("kiln.yaml"), "builtins:\n  comments: true\n")
        .unwrap_or_else(|e| panic!("kiln.yaml: {e}"));
    std::env::set_current_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
}

#[test]
fn every_recorded_run_is_the_same_but_the_pending_ones() {
    host_gives_builtin_comments();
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
