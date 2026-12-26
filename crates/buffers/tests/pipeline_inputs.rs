//! Which protos a run generates from and which it only compiles against, and
//! the descriptor set input. Ported from the Go tests of the source package
//! (`protofile_test.go` and the descriptor set half of `descriptorset_test.go`).

use buffers::pipeline::descset::read_set;
use buffers::pipeline::inputs::{Input, discover, is_dependency_only, plan_source};
use std::path::Path;

/// The descriptor set committed with the examples.
const EXAMPLE_SET: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/descriptors.binpb"
);

/// Writes files below a root, making the directories.
fn write_files(root: &Path, files: &[(&str, &str)]) {
    for (rel, body) in files {
        let full = root.join(rel);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir: {e}"));
        }
        std::fs::write(&full, body).unwrap_or_else(|e| panic!("write: {e}"));
    }
}

/// A fresh directory.
fn dir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"))
}

fn text(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

#[test]
fn dependency_only_paths_are_never_generated_from() {
    for p in [
        "google/protobuf/descriptor.proto",
        "google/api/annotations.proto",
        "google/rpc/status.proto",
        "google/type/date.proto",
        "google/longrunning/operations.proto",
        "buffers/v1/annotations.proto",
        "buf/validate/validate.proto",
    ] {
        assert!(is_dependency_only(p), "{p} should not be generated from");
    }
    for p in [
        "sensors/v1/sensors.proto",
        "googleapis_local/thing.proto",
        "my/google/thing.proto",
        "buffers/v2/mine.proto",
        "buf/mine/v1/mine.proto",
    ] {
        assert!(!is_dependency_only(p), "{p} is the user's own");
    }
}

#[test]
fn discover_returns_sorted_root_relative_proto_paths() {
    let root = dir();
    let proto = "syntax = \"proto3\";";
    write_files(
        root.path(),
        &[
            ("sensors/v1/sensors.proto", proto),
            ("sensors/v1/enums.proto", proto),
            ("root.proto", proto),
            ("notes.md", "not a proto"),
            ("sensors/v1/README", "also not"),
        ],
    );
    let got = discover(&[text(root.path())]).unwrap_or_default();
    assert_eq!(
        got,
        [
            "root.proto",
            "sensors/v1/enums.proto",
            "sensors/v1/sensors.proto"
        ]
    );
}

#[test]
fn discover_across_roots_lists_a_path_once() {
    let (a, b) = (dir(), dir());
    for d in [&a, &b] {
        write_files(
            d.path(),
            &[("shared/v1/thing.proto", "syntax = \"proto3\";")],
        );
    }
    let got = discover(&[text(a.path()), text(b.path())]).unwrap_or_default();
    assert_eq!(got, ["shared/v1/thing.proto"]);
}

#[test]
fn a_missing_root_is_an_error_with_the_go_sentence() {
    let root = dir();
    let absent = text(&root.path().join("absent"));
    let err = discover(std::slice::from_ref(&absent))
        .err()
        .unwrap_or_default();
    assert_eq!(
        err,
        format!("scan {absent}: lstat {absent}: no such file or directory")
    );
}

#[test]
fn a_plan_needs_paths_and_protos_and_findable_generate_names() {
    let err = plan_source(&Input::default()).err().unwrap_or_default();
    assert_eq!(err, "no proto paths given");
    let root = dir();
    let paths = vec![text(root.path())];
    let err = plan_source(&Input {
        paths: paths.clone(),
        ..Input::default()
    })
    .err();
    assert_eq!(err, Some(format!("no .proto files under {}", paths[0])));
    write_files(root.path(), &[("a/v1/a.proto", "syntax = \"proto3\";")]);
    let generate = vec!["nosuch/x.proto".to_string()];
    let planned = plan_source(&Input {
        paths: paths.clone(),
        generate,
        ..Input::default()
    })
    .unwrap_or_default();
    let want = format!(
        "compile: open {}/nosuch/x.proto: no such file or directory",
        paths[0]
    );
    assert!(planned.files.is_empty());
    assert_eq!(planned.pending, Some(want));
    let plan = plan_source(&Input {
        paths,
        ..Input::default()
    })
    .unwrap_or_default();
    assert_eq!(plan.files[0].0, "a/v1/a.proto");
}

#[test]
fn a_descriptor_set_selects_only_the_users_files() {
    let set = read_set(EXAMPLE_SET, &[]).unwrap_or_default();
    assert!(!set.targets.is_empty(), "nothing was picked for generation");
    assert!(
        set.targets.iter().all(|t| !is_dependency_only(t)),
        "{:?}",
        set.targets
    );
    // The dependencies are still carried, or imported types could not resolve.
    assert!(set.names.len() > set.targets.len());
}

#[test]
fn an_explicit_generate_list_narrows_the_set() {
    let only = vec!["sensors/v1/enums.proto".to_string()];
    let set = read_set(EXAMPLE_SET, &only).unwrap_or_default();
    assert_eq!(set.targets, only);
    let err = read_set(EXAMPLE_SET, &["nosuch.proto".to_string()]).err();
    assert_eq!(
        err.as_deref(),
        Some("build plugin request: no descriptor for generated file: nosuch.proto")
    );
}

#[test]
fn a_missing_malformed_or_empty_descriptor_set_is_an_error() {
    let root = dir();
    let absent = text(&root.path().join("absent.binpb"));
    let err = read_set(&absent, &[]).err().unwrap_or_default();
    assert_eq!(
        err,
        format!("read descriptor set: open {absent}: no such file or directory")
    );
    write_files(
        root.path(),
        &[
            ("bad.binpb", "this is not a descriptor set"),
            ("empty.binpb", ""),
        ],
    );
    let bad = text(&root.path().join("bad.binpb"));
    let err = read_set(&bad, &[]).err().unwrap_or_default();
    assert_eq!(
        err,
        format!("parse descriptor set {bad}: proto: cannot parse invalid wire-format data")
    );
    let empty = text(&root.path().join("empty.binpb"));
    let err = read_set(&empty, &[]).err().unwrap_or_default();
    assert_eq!(
        err,
        format!("descriptor set {empty} contains no files to generate from")
    );
}
