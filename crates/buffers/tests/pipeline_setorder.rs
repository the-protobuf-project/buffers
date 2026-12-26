//! The order of protogen's refusals for a descriptor set. It looks at the
//! import paths of the files it has before it says a file to generate is
//! missing; and it looks only at the files to generate and what they import.
//! The texts were measured on the old binary.

use buffers::cli::run;
use buffers::pipeline::KilnPipeline;
use buffers::pipeline::descset::{read_plan, read_set};
use kiln_abi::google::protobuf::FileOptions;
use kiln_abi::google::protobuf::{FileDescriptorProto, FileDescriptorSet};
use kiln_abi::prost::Message;

/// A file of one message with this `go_package`.
fn file(name: &str, go: &str) -> FileDescriptorProto {
    FileDescriptorProto {
        name: Some(name.into()),
        package: Some("p".into()),
        syntax: Some("proto3".into()),
        options: Some(FileOptions {
            go_package: Some(go.into()),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// What `generate` says and its code, for a set of `a.proto` (a bad path)
/// and `b.proto` (a good one), with `generate: LIST`.
fn generate(list: &str) -> (String, String, i32) {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let set = FileDescriptorSet {
        file: vec![file("a.proto", "nodots"), file("b.proto", "example.com/b")],
    };
    std::fs::write(dir.path().join("set.binpb"), set.encode_to_vec())
        .unwrap_or_else(|e| panic!("write: {e}"));
    let cfg = dir.path().join("buffers.yaml");
    let text = format!(
        "version: v1\nproto:\n  descriptor_set: set.binpb\n  generate: {list}\nout: out\nlock: buffers.lock\ngenerate:\n  - target: capnp\n"
    );
    std::fs::write(&cfg, text).unwrap_or_else(|e| panic!("config: {e}"));
    let argv = [
        "generate".to_string(),
        "-c".into(),
        cfg.to_string_lossy().into_owned(),
    ];
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&argv, &KilnPipeline::default(), &mut out, &mut err);
    let at = |b: Vec<u8>| String::from_utf8_lossy(&b).into_owned();
    (at(out), at(err), code)
}

/// The refusal for `a.proto`.
const INVALID: &str = "Error: build plugin request: invalid Go import path \"nodots\" for \"a.proto\"\n\nThe import path must contain at least one period ('.') or forward slash ('/') character.\n\nSee https://protobuf.dev/reference/go/go-generated#package for more information.\n\n";
/// The refusal for a file the set lacks.
const LACKS: &str = "Error: build plugin request: no descriptor for generated file: nosuch.proto\n";

#[test]
fn the_import_path_is_refused_before_a_missing_file() {
    for list in ["[nosuch.proto, a.proto]", "[a.proto, nosuch.proto]"] {
        assert_eq!(generate(list), (String::new(), INVALID.into(), 1), "{list}");
    }
}

#[test]
fn a_missing_file_is_refused_when_the_files_that_are_there_pass() {
    for list in ["[nosuch.proto]", "[b.proto, nosuch.proto]"] {
        assert_eq!(generate(list), (String::new(), LACKS.into(), 1), "{list}");
    }
}

#[test]
fn a_file_nobody_generates_or_imports_is_not_looked_at() {
    let (out, err, code) = generate("[b.proto]");
    assert_eq!((err.as_str(), code), ("", 0));
    assert!(out.contains("capnp"), "{out}");
}

#[test]
fn the_plan_notes_the_missing_file_and_the_set_refuses_it() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let at = dir.path().join("s.binpb");
    let set = FileDescriptorSet {
        file: vec![file("b.proto", "example.com/b")],
    };
    std::fs::write(&at, set.encode_to_vec()).unwrap_or_else(|e| panic!("write: {e}"));
    let at = at.to_string_lossy().into_owned();
    let want = vec!["nosuch.proto".to_string(), "b.proto".to_string()];
    let plan = read_plan(&at, &want).unwrap_or_default();
    assert_eq!(plan.targets, ["b.proto"]);
    assert_eq!(plan.missing.as_deref(), Some("nosuch.proto"));
    assert_eq!(
        read_set(&at, &want).err().as_deref(),
        Some("build plugin request: no descriptor for generated file: nosuch.proto")
    );
}
