//! A `paths:` entry that is a .proto file, as the old compiler read it: the file
//! is a root of its own and is named `.`, and a file in the way of a lookup is
//! "not a directory".

use buffers::pipeline::build::schema;
use buffers::pipeline::inputs::Input;
use buffers::pipeline::kiln;
use buffers_core::graph::{Options, Schema};
use std::path::Path;

const A: &str =
    "syntax = \"proto3\";\npackage a.v1;\nimport \"b/v1/b.proto\";\nmessage A { b.v1.B b = 1; }\n";
const B: &str = "syntax = \"proto3\";\npackage b.v1;\nmessage B { string s = 1; }\n";
const BAD: &str = "syntax = \"proto3\";\npackage bad.v1;\nmessage {\n";

/// A tree of protos in a fresh directory.
fn tree() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    for (rel, body) in [
        ("a/v1/a.proto", A),
        ("b/v1/b.proto", B),
        ("bad/v1/bad.proto", BAD),
    ] {
        let full = d.path().join(rel);
        if let Some(p) = full.parent() {
            std::fs::create_dir_all(p).unwrap_or_else(|e| panic!("mkdir: {e}"));
        }
        std::fs::write(&full, body).unwrap_or_else(|e| panic!("write: {e}"));
    }
    d
}

/// Compiles with the given paths and generate list, each below `root`.
fn compile(
    root: &Path,
    paths: &[&str],
    imports: &[&str],
    generate: &[&str],
) -> Result<Schema, String> {
    let kiln = kiln::locate().unwrap_or_else(|e| panic!("these tests run kiln: {e}"));
    let at = |l: &[&str]| -> Vec<String> {
        l.iter()
            .map(|p| root.join(p).to_string_lossy().into_owned())
            .collect()
    };
    let input = Input {
        paths: at(paths),
        imports: at(imports),
        generate: generate.iter().map(|g| (*g).to_string()).collect(),
        ..Input::default()
    };
    schema(&input, &Options::default(), Some(&kiln))
}

#[test]
fn a_proto_file_as_a_path_is_compiled_as_dot() {
    let t = tree();
    let s = compile(t.path(), &["b/v1/b.proto"], &[], &[]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(s.files.len(), 1);
    assert_eq!(s.files[0].path, ".");
}

#[test]
fn a_file_in_front_of_the_root_that_holds_an_import_is_not_a_directory() {
    let t = tree();
    let a = t.path().join("a/v1/a.proto");
    let err = compile(t.path(), &["a/v1/a.proto"], &["."], &[])
        .err()
        .unwrap_or_default();
    assert_eq!(
        err,
        format!(
            "compile: .:3:8: open {}/b/v1/b.proto: not a directory",
            a.display()
        )
    );
}

#[test]
fn a_target_in_the_way_of_a_file_is_not_a_directory() {
    let t = tree();
    let b = t.path().join("b/v1/b.proto");
    let err = compile(t.path(), &["b/v1/b.proto"], &["."], &["b/v1/b.proto"]).err();
    assert_eq!(
        err.unwrap_or_default(),
        format!(
            "compile: open {}/b/v1/b.proto: not a directory",
            b.display()
        )
    );
}

#[test]
fn a_directory_found_for_a_name_cannot_be_read() {
    let t = tree();
    let err = compile(t.path(), &["b", "b/v1/b.proto"], &[], &[])
        .err()
        .unwrap_or_default();
    assert!(err.starts_with("compile: read "), "{err}");
    assert!(err.ends_with(": is a directory"), "{err}");
}

#[test]
fn a_missing_target_is_reported_after_the_problems_of_the_others() {
    let t = tree();
    let err = compile(t.path(), &["."], &[], &["nosuch.proto", "bad/v1/bad.proto"]).err();
    assert!(
        err.unwrap_or_default()
            .starts_with("compile: bad/v1/bad.proto:3:")
    );
    let err = compile(t.path(), &["."], &[], &["nosuch.proto", "b/v1/b.proto"]).err();
    assert!(err.unwrap_or_default().starts_with("compile: open "));
}
