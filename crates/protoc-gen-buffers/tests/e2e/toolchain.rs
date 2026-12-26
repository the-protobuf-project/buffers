//! The emitted schema compiled with the real flatc, capnp and thrift.
//!
//! A golden test says the output has not changed; this says it is valid: that
//! flatc accepts every id, attribute and include, and capnp every ordinal,
//! identifier and type id. A schema can be byte-stable and still not compile.
//!
//! Thrift is described as resolving a name where it is used, which would make
//! declaration order load-bearing. Its compiler does no such thing: forward and
//! mutually recursive structs compile on every backend, so the target emits
//! declarations in proto order. That is a claim about someone else's compiler, so
//! it is checked against the compiler.

use crate::harness::render;
use crate::tools::{
    capnp_schemas_present, first_lines, require_tool, run_in, schema_files, write_tree,
};
use std::path::Path;
use std::process::Command;

/// Runs one compile per schema file and returns every rejection.
fn each_file(dir: &Path, ext: &str, make: impl Fn(&str) -> Command, lines: usize) {
    let mut failed = Vec::new();
    for file in schema_files(dir, ext) {
        if let Err(e) = run_in(dir, make(&file)) {
            failed.push(format!("{file}: {}", first_lines(&e, lines)));
        }
    }
    assert!(
        failed.is_empty(),
        "the compiler rejected the generated schema:\n{}",
        failed.join("\n")
    );
}

/// A scratch directory for compiler output.
fn scratch() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"))
}

#[test]
fn flatc_accepts_the_schema() {
    let Some(flatc) = require_tool("flatc") else {
        return;
    };
    let dir = write_tree(&render("flatbuffers"));
    // --cpp is the least demanding backend; only parsing and resolving matter.
    let out = scratch();
    each_file(
        dir.path(),
        ".fbs",
        |file| {
            let mut cmd = Command::new(&flatc);
            cmd.args(["--cpp", "-o"])
                .arg(out.path())
                .arg("-I")
                .arg(dir.path())
                .arg(file);
            cmd
        },
        1000,
    );
}

#[test]
fn capnp_accepts_the_schema() {
    let Some(capnp) = require_tool("capnp") else {
        return;
    };
    if !capnp_schemas_present() {
        return;
    }
    let dir = write_tree(&render("capnp"));
    // -o- parses, links and writes the compiled schema to stdout without a
    // language generator, so no capnpc-* plugin is needed.
    each_file(
        dir.path(),
        ".capnp",
        |file| {
            let mut cmd = Command::new(&capnp);
            cmd.args(["compile", "-I"])
                .arg(dir.path())
                .args(["-o-", file]);
            cmd
        },
        12,
    );
}

#[test]
fn thrift_accepts_the_schema() {
    let Some(thrift) = require_tool("thrift") else {
        return;
    };
    let dir = write_tree(&render("thrift"));
    // One file per call: the Thrift compiler takes exactly one input.
    let out = scratch();
    each_file(
        dir.path(),
        ".thrift",
        |file| {
            let mut cmd = Command::new(&thrift);
            cmd.args(["--gen", "cpp", "-out"])
                .arg(out.path())
                .arg("-I")
                .arg(dir.path())
                .arg(file);
            cmd
        },
        12,
    );
}
