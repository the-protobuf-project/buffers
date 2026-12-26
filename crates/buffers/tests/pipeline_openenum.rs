//! A proto3 field of a closed enum on the command line. Go's descriptor check
//! refused it when the old tool built the plugin request, and kiln 0.4.4 does
//! not (kiln issue #121). The texts were measured on the old binary and are
//! those of the same-output case `open-enum-refusal`.

use buffers::cli::run;
use buffers::pipeline::KilnPipeline;

/// The proto2 file with the closed enum.
const CLOSED: &str = "syntax = \"proto2\";\npackage probe.oe.v1;\noption go_package = \"example.com/oe;oe\";\nenum Closed { CLOSED_A = 1; CLOSED_B = 2; }\n";

/// A config that generates wire from every proto under `proto`.
const CONFIG: &str = "version: v1\nproto:\n  paths: [proto]\nout: out\nlock: buffers.lock\ngenerate:\n  - target: wire\n";

/// A proto3 file that imports the closed enum, with this body.
fn proto3(body: &str, go: &str) -> String {
    format!(
        "syntax = \"proto3\";\npackage probe.oe.v1;\noption go_package = \"{go}\";\nimport \"probe/oe/v1/oe.proto\";\n{body}\n"
    )
}

/// What `buffers generate` says on stderr, its code, and whether it wrote anything.
fn generate(files: &[(&str, String)], lock: Option<&str>) -> (String, i32, bool) {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let mut all = files.to_vec();
    all.push(("oe.proto", CLOSED.to_string()));
    for (name, text) in &all {
        let at = dir.path().join("proto/probe/oe/v1").join(name);
        std::fs::create_dir_all(at.parent().unwrap_or(dir.path())).unwrap_or_default();
        std::fs::write(&at, text).unwrap_or_else(|e| panic!("write: {e}"));
    }
    if let Some(text) = lock {
        std::fs::write(dir.path().join("buffers.lock"), text).unwrap_or_default();
    }
    let cfg = dir.path().join("buffers.yaml");
    std::fs::write(&cfg, CONFIG).unwrap_or_else(|e| panic!("config: {e}"));
    let argv = [
        "generate".to_string(),
        "-c".to_string(),
        cfg.display().to_string(),
    ];
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&argv, &KilnPipeline::default(), &mut out, &mut err);
    let wrote = dir.path().join("out").exists();
    (String::from_utf8_lossy(&err).into_owned(), code, wrote)
}

/// The refusal as the command line prints it.
fn refusal(file: &str, field: &str) -> String {
    format!(
        "Error: build plugin request: invalid FileDescriptorProto \"probe/oe/v1/{file}\": proto:\u{a0}message field \"probe.oe.v1.{field}\" using proto3 semantics may only depend on open enums\n"
    )
}

#[test]
fn an_optional_field_of_a_closed_enum_is_refused_and_nothing_is_written() {
    let bad = proto3(
        "message Holder3 { optional Closed c = 1; }",
        "example.com/oe;oe",
    );
    let (err, code, wrote) = generate(&[("oe3.proto", bad)], None);
    assert_eq!(
        (err, code, wrote),
        (refusal("oe3.proto", "Holder3.c"), 1, false)
    );
}

#[test]
fn the_first_field_and_the_first_file_are_named() {
    let two = proto3(
        "message H { optional Closed d = 2; optional Closed c = 1; }",
        "example.com/oe;oe",
    );
    let other = proto3("message B { optional Closed c = 1; }", "example.com/oe;oe");
    let files = [("b3.proto", other), ("a3.proto", two)];
    assert_eq!(generate(&files, None).0, refusal("a3.proto", "H.d"));
}

#[test]
fn an_import_is_looked_at_before_the_file_that_imports_it() {
    let a = proto3(
        "import \"probe/oe/v1/b3.proto\"; message A { optional Closed c = 1; }",
        "example.com/oe;oe",
    );
    let b = proto3("message B { optional Closed c = 1; }", "example.com/oe;oe");
    assert_eq!(
        generate(&[("a3.proto", a), ("b3.proto", b)], None).0,
        refusal("b3.proto", "B.c")
    );
}

#[test]
fn the_import_path_rules_and_the_ledger_come_in_a_fixed_order() {
    let bad = proto3("message H { optional Closed c = 1; }", "foo");
    let (err, code, _) = generate(&[("oe3.proto", bad)], None);
    assert_eq!(code, 1);
    assert!(err.starts_with("Error: build plugin request: invalid Go import path \"foo\""));
    let bad = proto3("message H { optional Closed c = 1; }", "example.com/oe;oe");
    let (err, _, _) = generate(&[("oe3.proto", bad)], Some("garbage: ["));
    assert_eq!(err, refusal("oe3.proto", "H.c"));
}

#[test]
fn a_proto3_file_that_does_not_use_the_closed_enum_passes() {
    let ok = proto3("message H { int32 x = 1; }", "example.com/oe;oe");
    let (err, code, wrote) = generate(&[("ok.proto", ok)], None);
    assert_eq!((err.as_str(), code, wrote), ("", 0, true));
}
