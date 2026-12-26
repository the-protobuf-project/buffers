//! `google.protobuf.NullValue`, the one well-known type that is an enum rather
//! than a message.
//!
//! Every target substitutes the well-known messages, but an enum field once took
//! the ordinary path and was rendered as a reference into google/protobuf/struct,
//! a file no target emits. capnp then refused the schema ("Not defined: Struct"),
//! so a proto with a null arm in a oneof could not be mirrored.

use crate::harness::{Tree, read_tree, run_kiln};
use crate::tools::{require_tool, run_in, schema_files, write_tree};
use std::fs;
use std::process::Command;

/// The proto of the fixture.
const NULLABLE: &str = "syntax = \"proto3\";
package nullable.v1;
import \"google/protobuf/struct.proto\";

// Reading is a value that may be null.
message Reading {
  // The value.
  oneof kind {
    // Explicitly no value.
    google.protobuf.NullValue null_value = 1;
    // A number.
    double number_value = 2;
  }
}
";

/// Renders the fixture through one target.
fn render_nullable(target: &str) -> Tree {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let proto = dir.path().join("protos/nullable/v1/reading.proto");
    let parent = proto.parent().unwrap_or(dir.path());
    fs::create_dir_all(parent).unwrap_or_else(|e| panic!("create dir: {e}"));
    fs::write(&proto, NULLABLE).unwrap_or_else(|e| panic!("write proto: {e}"));
    let out = dir.path().join("out");
    if let Err(e) = run_kiln(
        &dir.path().join("protos"),
        &out,
        &[("target", target), ("lock", "")],
    ) {
        panic!("render {target}: {e}");
    }
    read_tree(&out)
}

/// The schema rendered for the fixture's one file, wherever the target laid it
/// out: nullable/v1/ for most, nullable_v1/msg/ for ROS.
fn emitted(files: &Tree, ext: &str) -> String {
    for (path, body) in files {
        if path.starts_with("nullable") && path.ends_with(ext) {
            return String::from_utf8_lossy(body).into_owned();
        }
    }
    panic!("no nullable/*{ext} was rendered");
}

/// A null arm must not name the type it stands for, in any target's syntax. A name
/// derived from the field, like FlatBuffers' ReadingKindNullValue, is fine.
fn never_references_struct(target: &str, ext: &str) {
    let got = emitted(&render_nullable(target), ext);
    for bad in [
        "Struct.",
        "google.protobuf",
        "google/protobuf",
        "google_protobuf",
        ":NullValue",
        " NullValue;",
        "/NullValue",
        "struct.NullValue",
    ] {
        assert!(
            !got.contains(bad),
            "{target} output references {bad:?}:\n{got}"
        );
    }
}

#[test]
fn a_null_value_never_references_struct_proto_capnp() {
    never_references_struct("capnp", ".capnp");
}

#[test]
fn a_null_value_never_references_struct_proto_flatbuffers() {
    never_references_struct("flatbuffers", ".fbs");
}

#[test]
fn a_null_value_never_references_struct_proto_thrift() {
    never_references_struct("thrift", ".thrift");
}

#[test]
fn a_null_value_never_references_struct_proto_ros() {
    never_references_struct("ros", ".msg");
}

#[test]
fn capnp_renders_a_null_arm_as_void_and_compiles() {
    let files = render_nullable("capnp");
    let got = emitted(&files, ".capnp");
    assert!(got.contains(":Void;"), "the null arm is not Void:\n{got}");
    let Some(capnp) = require_tool("capnp") else {
        return;
    };
    let dir = write_tree(&files);
    for file in schema_files(dir.path(), ".capnp") {
        let mut cmd = Command::new(&capnp);
        cmd.args(["compile", "-I"])
            .arg(dir.path())
            .args(["-o-", &file]);
        if let Err(e) = run_in(dir.path(), cmd) {
            panic!("capnp rejected {file}: {e}");
        }
    }
}

#[test]
fn flatc_accepts_a_null_arm() {
    let Some(flatc) = require_tool("flatc") else {
        return;
    };
    let dir = write_tree(&render_nullable("flatbuffers"));
    for file in schema_files(dir.path(), ".fbs") {
        let scratch = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
        let mut cmd = Command::new(&flatc);
        cmd.args(["--cpp", "-o"])
            .arg(scratch.path())
            .arg("-I")
            .arg(dir.path())
            .arg(&file);
        if let Err(e) = run_in(dir.path(), cmd) {
            panic!("flatc rejected {file}: {e}");
        }
    }
}
