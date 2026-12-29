//! `buffers generate` and `buffers doctor` with the erpc target, here with a stand-in
//! erpcgen, and what the target must leave alone: the ledger and the output of every
//! other target.

#[path = "nanopb_support.rs"]
mod nanopb_support;

use nanopb_support::{project, read_tree, run, script, write};
use std::path::Path;

const PROTO: &str = "syntax = \"proto3\";\npackage p.v1;\nimport \"buffers/v1/annotations.proto\";\noption java_package = \"com.example.p.v1\";\nmessage M {\n  string name = 1;\n  optional int32 a = 2;\n}\nservice S {\n  option (buffers.v1.service).erpc_id = 5;\n  rpc Get(M) returns (M);\n}\n";

/// Adds its arguments to a file next to itself.
const FAKE: &str = "#!/bin/sh\necho \"$@\" >> \"$0.args\"\nexit 0\n";

/// The other targets, which emit a schema and compile nothing here.
const OTHERS: &str = "  - target: flatbuffers\n  - target: capnp\n  - target: thrift\n  - target: ros\n  - target: wire\n  - target: nanopb\n";

/// A project with these entries and the options of this repository, `erpc_id` included.
fn with_options(entries: &str) -> tempfile::TempDir {
    let dir = project(PROTO, entries);
    let ours = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../protoc-gen-buffers/testdata/calls-erpc/imports/buffers/v1");
    for name in ["annotations.proto", "rpc.proto", "schema.proto"] {
        let text =
            std::fs::read_to_string(ours.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        write(&dir.path().join("imports/buffers/v1").join(name), &text);
    }
    dir
}

#[test]
fn erpcgen_runs_once_for_each_language_with_the_places_its_imports_need() {
    let dir = with_options("  - target: erpc\n    languages: [c, python, java]\n");
    script(dir.path(), "bin/erpcgen", FAKE);
    let (out, err, code) = run(dir.path(), &["generate"]);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("erpc         -> out/erpc-java (java)\n"),
        "{out}"
    );
    let args = std::fs::read_to_string(dir.path().join("bin/erpcgen.args")).unwrap_or_default();
    let lines: Vec<&str> = args.lines().collect();
    assert_eq!(lines.len(), 3, "{args}");
    for (line, start, inside) in [
        (lines[0], "-g c -o ", "/out/erpc-c -I "),
        (lines[1], "-g py -o ", "/out/erpc-python/services -I "),
        (
            lines[2],
            "-g java -o ",
            "/out/erpc-java/com/example/p/v1 -I ",
        ),
    ] {
        assert!(line.starts_with(start) && line.contains(inside), "{line}");
        assert!(line.ends_with(" services.erpc"), "{line}");
    }
    assert!(lines[2].contains(" -p com.example.p.v1 "), "{args}");
}

#[test]
fn a_missing_erpcgen_and_another_language_are_told() {
    let dir = with_options("  - target: erpc\n    languages: [c]\n");
    let (_, err, code) = run(dir.path(), &["generate"]);
    assert_eq!(code, 1);
    let want = "erpcgen is not on PATH, and the erpc target needs it to produce c.\n    install: see https://github.com/EmbeddedRPC/erpc/releases\n";
    assert!(err.contains(want), "{err}");
    let (_, err, code) = run(dir.path(), &["generate", "--lang", "go"]);
    assert_eq!(code, 1);
    let want = "erpc cannot emit \"go\"; supported: c, python, java";
    assert!(err.contains(want), "{err}");
}

/// The same project with and without the target writes the same ledger and the same
/// files of every other target, byte for byte.
#[test]
fn the_ledger_and_the_other_targets_do_not_change() {
    let without = with_options(OTHERS);
    let with = with_options(&format!("{OTHERS}  - target: erpc\n"));
    for dir in [&without, &with] {
        let (_, err, code) = run(dir.path(), &["generate"]);
        assert_eq!(code, 0, "{err}");
    }
    let (before, mut after) = (read_tree(without.path()), read_tree(with.path()));
    let ours = after.remove("out/erpc/services.erpc");
    assert!(ours.is_some(), "{:?}", after.keys());
    assert!(before.contains_key("buffers.lock") && before.len() > 6);
    assert!(
        before == after,
        "a file of another target or the ledger changed"
    );
}

#[test]
fn doctor_counts_erpcgen_only_when_the_config_asks_for_a_language() {
    let schema = with_options("  - target: erpc\n");
    let (out, err, _) = run(schema.path(), &["doctor", "--strict"]);
    assert_eq!(err, "Error: 3 compiler(s) missing\n");
    let row = "c, python, java  erpcgen   NOT INSTALLED (optional)\n";
    assert!(out.contains(row), "{out}");
    let java = with_options("  - target: erpc\n    languages: [java]\n");
    let (_, err, _) = run(java.path(), &["doctor", "--strict"]);
    assert_eq!(err, "Error: 4 compiler(s) missing\n");
    script(
        java.path(),
        "bin/erpcgen",
        "#!/bin/sh\necho erpcgen 1.14.0\n",
    );
    let (out, err, _) = run(java.path(), &["doctor", "--strict"]);
    assert_eq!(err, "Error: 3 compiler(s) missing\n");
    assert!(
        out.contains("c, python, java  erpcgen   ok — erpcgen 1.14.0\n"),
        "{out}"
    );
}
