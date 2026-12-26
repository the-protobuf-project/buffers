//! The real flatcc over the example schemas. A missing flatcc fails the test when
//! BUFFERS_REQUIRE_TOOLCHAINS=1 and is named in one line otherwise. The headers
//! are also compiled as C11 when FLATCC_INCLUDE names flatcc's include directory.

use super::support::{TempDir, require_tool, tree};
use crate::tools::{FLATCC, tools};
use crate::{Request, run, version};
use std::path::Path;
use std::process::Command;

/// The directory the example schemas are emitted into.
const SCHEMAS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/generated/flatbuffers"
);

/// The schema directory as an absolute path: under Bazel the manifest directory
/// is relative to the runfiles, and one test runs flatcc in another directory.
fn schemas() -> String {
    std::path::absolute(SCHEMAS)
        .unwrap_or_else(|e| panic!("schemas: {e}"))
        .to_string_lossy()
        .into_owned()
}

/// A request for C over some example files.
fn request(out: &TempDir, files: &[&str]) -> Request {
    Request {
        target: "flatbuffers".into(),
        language: "c".into(),
        schema_dir: schemas(),
        out_dir: format!("{}/gen", out.path()),
        files: files.iter().map(|f| (*f).to_string()).collect(),
        ..Request::default()
    }
}

/// Compiles every generated header as C11, when flatcc's headers are at hand.
fn syntax_check(dir: &str, names: &[&str]) {
    let Ok(include) = std::env::var("FLATCC_INCLUDE") else {
        println!("skipped: FLATCC_INCLUDE is not set");
        return;
    };
    if require_tool("cc").is_none() {
        return;
    }
    for name in names {
        let header = format!("{dir}/{name}");
        let out = Command::new("cc")
            .args([
                "-std=c11",
                "-fsyntax-only",
                "-x",
                "c",
                "-I",
                &include,
                "-I",
                dir,
                &header,
            ])
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{name}:\n{err}");
    }
}

#[test]
fn geometry_and_enums_generate_reader_builder_and_verifier_headers_that_compile() {
    if require_tool("flatcc").is_none() {
        return;
    }
    let out = TempDir::new();
    let files = ["sensors/v1/enums.fbs", "sensors/v1/geometry.fbs"];
    run(&request(&out, &files)).unwrap();
    let got = tree(&out.path());
    for stem in ["enums", "geometry"] {
        for kind in ["reader", "builder", "verifier"] {
            assert!(got.contains(&format!("gen/{stem}_{kind}.h")), "{got:?}");
        }
    }
    let gen_dir = format!("{}/gen", out.path());
    syntax_check(
        &gen_dir,
        &["enums_reader.h", "enums_builder.h", "enums_verifier.h"],
    );
    syntax_check(
        &gen_dir,
        &[
            "geometry_reader.h",
            "geometry_builder.h",
            "geometry_verifier.h",
        ],
    );
    assert!(
        version(FLATCC).starts_with("version: "),
        "{:?}",
        version(FLATCC)
    );
}

#[test]
fn wellknown_generates_and_compiles() {
    if require_tool("flatcc").is_none() {
        return;
    }
    let out = TempDir::new();
    run(&request(&out, &["buffers/wellknown.fbs"])).unwrap();
    let gen_dir = format!("{}/gen", out.path());
    assert!(Path::new(&format!("{gen_dir}/wellknown_reader.h")).is_file());
    let kinds = [
        "wellknown_reader.h",
        "wellknown_builder.h",
        "wellknown_verifier.h",
    ];
    syntax_check(&gen_dir, &kinds);
}

/// flatcc refuses sensors.fbs as emitted: it declares the attribute `shared`
/// (line 107), which flatcc does not know. The driver runs flatcc in a copy that
/// declares it, so the same schema generates, and its headers compile.
#[test]
fn sensors_is_refused_as_emitted_and_accepted_in_the_copy() {
    let Some(flatcc) = require_tool("flatcc") else {
        return;
    };
    let out = TempDir::new();
    let req = request(&out, &["sensors/v1/sensors.fbs"]);
    let args = (tools().get(FLATCC).unwrap().args)(&req).unwrap();
    let said = Command::new(flatcc)
        .args(&args)
        .current_dir(schemas())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&said.stderr);
    assert!(!said.status.success());
    assert!(
        stderr.contains("'shared': unknown attribute not declared"),
        "{stderr}"
    );
    run(&req).unwrap();
    let gen_dir = format!("{}/gen", out.path());
    assert!(Path::new(&format!("{gen_dir}/sensors_reader.h")).is_file());
    syntax_check(
        &gen_dir,
        &[
            "sensors_reader.h",
            "sensors_builder.h",
            "sensors_verifier.h",
        ],
    );
}
