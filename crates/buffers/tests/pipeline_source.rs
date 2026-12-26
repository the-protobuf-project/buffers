//! Compiling protos and descriptor sets through kiln: comments, Go packages,
//! the order of files, compile errors and editions. Ported from the compile
//! half of `descriptorset_test.go`.

use buffers::pipeline::build::schema;
use buffers::pipeline::inputs::Input;
use buffers::pipeline::kiln;
use buffers_core::graph::{Options, Schema};
use std::path::Path;

const EXAMPLE_SET: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/descriptors.binpb"
);
const THING: &str = "syntax = \"proto3\";\npackage a.v1;\n\n// Thing is documented.\nmessage Thing {\n  // field is documented too.\n  string field = 1;\n}\n";

/// A tree of protos in a fresh directory.
fn tree(files: &[(&str, &str)]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    for (rel, body) in files {
        let full = d.path().join(rel);
        if let Some(p) = full.parent() {
            std::fs::create_dir_all(p).unwrap_or_else(|e| panic!("mkdir: {e}"));
        }
        std::fs::write(&full, body).unwrap_or_else(|e| panic!("write: {e}"));
    }
    d
}

/// Compiles the tree, with the kiln of the environment.
fn compile(root: &Path, generate: &[&str]) -> Result<Schema, String> {
    let kiln = kiln::locate().unwrap_or_else(|e| panic!("these tests run kiln: {e}"));
    let input = Input {
        paths: vec![root.to_string_lossy().into_owned()],
        generate: generate.iter().map(|g| (*g).to_string()).collect(),
        ..Input::default()
    };
    schema(&input, &Options::default(), Some(&kiln))
}

#[test]
fn source_compiles_and_carries_comments() {
    let t = tree(&[("a/v1/thing.proto", THING)]);
    let s = compile(t.path(), &[]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(s.files.len(), 1);
    let m = s.message("a.v1.Thing");
    assert!(
        m.is_some_and(|m| !m.doc.is_empty()),
        "the message comment was dropped"
    );
    let f = m.and_then(|m| m.field("field"));
    assert!(
        f.is_some_and(|f| !f.doc.is_empty()),
        "the field comment was dropped"
    );
}

#[test]
fn a_proto_without_go_package_is_usable_and_a_declared_one_is_kept() {
    let t = tree(&[("a/v1/thing.proto", THING)]);
    let s = compile(t.path(), &[]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(s.files[0].go_import, "");
    let declared = THING.replace(
        "package a.v1;",
        "package a.v1;\noption go_package = \"example.com/gen/av1;av1\";",
    );
    let t = tree(&[("a/v1/thing.proto", &declared)]);
    let s = compile(t.path(), &[]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        (
            s.files[0].go_import.as_str(),
            s.files[0].go_package.as_str()
        ),
        ("example.com/gen/av1", "av1")
    );
}

#[test]
fn a_compile_error_has_the_shape_of_the_old_one() {
    let t = tree(&[("bad.proto", "syntax = \"proto3\"; message {")]);
    let err = compile(t.path(), &[]).err().unwrap_or_default();
    assert!(err.starts_with("compile: bad.proto:1:"), "{err}");
    let t = tree(&[(
        "a.proto",
        "syntax = \"proto3\";\npackage a;\nimport \"nosuch/x.proto\";\n",
    )]);
    let err = compile(t.path(), &[]).err().unwrap_or_default();
    let want = format!(
        "compile: a.proto:3:8: open {}/nosuch/x.proto: no such file or directory",
        t.path().display()
    );
    assert_eq!(err, want);
}

#[test]
fn edition_2023_is_read_and_2024_is_refused_with_its_position() {
    let body =
        "package a.v1;\noption go_package = \"example.com/a\";\nmessage A { string x = 1; }\n";
    let t = tree(&[("a.proto", &format!("edition = \"2023\";\n{body}"))]);
    assert!(compile(t.path(), &[]).is_ok());
    let t = tree(&[("a.proto", &format!("// c\n\tedition = \"2024\";\n{body}"))]);
    let err = compile(t.path(), &[]).err().unwrap_or_default();
    assert_eq!(
        err,
        "compile: a.proto:2:19: edition value \"2024\" not recognized; should be one of [\"2023\"]"
    );
}

#[test]
fn every_edition_but_2023_is_refused_in_the_words_of_2024() {
    for year in ["2025", "2026", "2027"] {
        let text = format!("edition = \"{year}\";\npackage a.v1;\nmessage A {{ string x = 1; }}\n");
        let t = tree(&[("a.proto", &text)]);
        let err = compile(t.path(), &[]).err().unwrap_or_default();
        let want = format!(
            "compile: a.proto:1:11: edition value \"{year}\" not recognized; should be one of [\"2023\"]"
        );
        assert_eq!(err, want);
    }
}

#[test]
fn generate_narrows_the_files_and_imports_come_first() {
    let a = "syntax = \"proto3\";\npackage p;\noption go_package = \"example.com/p\";\nimport \"z.proto\";\nmessage A { Z z = 1; }\n";
    let z = "syntax = \"proto3\";\npackage p;\noption go_package = \"example.com/p\";\nmessage Z { string s = 1; }\n";
    let t = tree(&[("a.proto", a), ("z.proto", z)]);
    let all = compile(t.path(), &[]).unwrap_or_else(|e| panic!("{e}"));
    let paths: Vec<&str> = all.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(
        paths,
        ["z.proto", "a.proto"],
        "dependencies come before their importers"
    );
    let only = compile(t.path(), &["a.proto"]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(only.files.len(), 1);
    assert!(
        only.message("p.Z").is_some(),
        "imported types are still known"
    );
}

#[test]
fn a_descriptor_set_builds_the_graph_of_its_own_files() {
    let kiln = kiln::locate().unwrap_or_else(|e| panic!("these tests run kiln: {e}"));
    let input = Input {
        descriptor_set: EXAMPLE_SET.to_string(),
        ..Input::default()
    };
    let s = schema(&input, &Options::default(), Some(&kiln)).unwrap_or_else(|e| panic!("{e}"));
    assert!(!s.files.is_empty());
    assert!(
        s.files
            .iter()
            .all(|f| !buffers::pipeline::inputs::is_dependency_only(&f.path))
    );
}
