//! `buffers generate` and `buffers doctor` with the nanopb target, here with a
//! stand-in nanopb_generator, and what the target must leave alone: the ledger and
//! the output of every other target.

#[path = "nanopb_support.rs"]
mod nanopb_support;

use nanopb_support::{project, read_tree, run, script};

const PROTO: &str = "syntax = \"proto3\";\npackage p.v1;\nmessage M {\n  string name = 1;\n  bytes blob = 2;\n  oneof o {\n    int32 a = 3;\n    string b = 4;\n  }\n}\nenum E {\n  E_UNSPECIFIED = 0;\n  E_ONE = 5;\n}\n";

/// Records the arguments next to itself.
const FAKE: &str = "#!/bin/sh\necho \"$@\" > \"$0.args\"\nexit 0\n";

/// The other targets, which emit a schema and compile nothing here.
const OTHERS: &str = "  - target: flatbuffers\n  - target: capnp\n  - target: thrift\n  - target: ros\n  - target: wire\n";

#[test]
fn c_is_generated_from_the_protos_of_this_run_and_not_from_an_old_options_file() {
    let dir = project(PROTO, "  - target: nanopb\n    languages: [c]\n");
    script(dir.path(), "bin/nanopb_generator", FAKE);
    let old = dir.path().join("out/nanopb/gone.options");
    std::fs::create_dir_all(dir.path().join("out/nanopb")).unwrap_or_default();
    std::fs::write(&old, "").unwrap_or_default();
    let (out, err, code) = run(dir.path(), &["generate"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("nanopb       -> out/nanopb-c (c)\n"), "{out}");
    let bin = dir.path().join("bin/nanopb_generator.args");
    let args = std::fs::read_to_string(bin).unwrap_or_default();
    assert!(args.starts_with("-q -I "), "{args}");
    assert!(args.trim_end().ends_with("/p/v1/p.proto.pb"), "{args}");
    assert!(!args.contains("gone"), "{args}");
}

#[test]
fn an_unbounded_field_is_a_warning_with_its_fix_and_not_an_error() {
    let dir = project(PROTO, "  - target: nanopb\n");
    let (_, err, code) = run(dir.path(), &["generate"]);
    assert_eq!(code, 0, "{err}");
    let want = "warning: target: p.v1.M.name: this string field has no bound, so nanopb makes it a callback that the firmware has to write\n    fix: set (buffers.v1.field).max_len to the most bytes";
    assert!(err.contains(want), "{err}");
}

#[test]
fn a_missing_generator_and_another_language_are_told() {
    let dir = project(PROTO, "  - target: nanopb\n    languages: [c]\n");
    let (_, err, code) = run(dir.path(), &["generate"]);
    assert_eq!(code, 1);
    assert!(
        err.contains("nanopb_generator is not on PATH, and the nanopb target needs it"),
        "{err}"
    );
    let (_, err, code) = run(dir.path(), &["generate", "--lang", "go"]);
    assert_eq!(code, 1);
    assert!(
        err.contains("nanopb cannot emit \"go\"; supported: c"),
        "{err}"
    );
}

/// The proof that the target takes no slot: the same project with and without it
/// writes the same ledger and the same files of every other target, byte for byte.
#[test]
fn the_ledger_and_the_other_targets_do_not_change() {
    let without = project(PROTO, OTHERS);
    let with = project(PROTO, &format!("{OTHERS}  - target: nanopb\n"));
    for dir in [&without, &with] {
        let (_, err, code) = run(dir.path(), &["generate"]);
        assert_eq!(code, 0, "{err}");
    }
    let mut after = read_tree(with.path());
    let ours = after.remove("out/nanopb/p/v1/p.options");
    assert!(ours.is_some(), "{:?}", after.keys());
    let before = read_tree(without.path());
    assert!(
        before.contains_key("buffers.lock") && before.len() > 6,
        "{:?}",
        before.keys()
    );
    assert!(
        before == after,
        "a file of another target or the ledger changed"
    );
    let alone = project(PROTO, "  - target: nanopb\n");
    let (_, err, code) = run(alone.path(), &["generate"]);
    assert_eq!(code, 0, "{err}");
    let lock = read_tree(alone.path()).remove("buffers.lock");
    assert!(
        lock.as_ref() == before.get("buffers.lock"),
        "the ledger of nanopb alone differs"
    );
}

#[test]
fn doctor_counts_the_generator_only_when_the_config_asks_it_for_c() {
    let schema = project(PROTO, "  - target: nanopb\n");
    let (out, err, _) = run(schema.path(), &["doctor", "--strict"]);
    assert_eq!(err, "Error: 3 compiler(s) missing\n");
    assert!(
        out.contains("c                nanopb_generator  NOT INSTALLED (optional)\n"),
        "{out}"
    );
    let c = project(PROTO, "  - target: nanopb\n    languages: [c]\n");
    let (_, err, _) = run(c.path(), &["doctor", "--strict"]);
    assert_eq!(err, "Error: 4 compiler(s) missing\n");
    script(
        c.path(),
        "bin/nanopb_generator",
        "#!/bin/sh\necho nanopb-0.4.9.3\n",
    );
    let (out, err, _) = run(c.path(), &["doctor", "--strict"]);
    assert_eq!(err, "Error: 3 compiler(s) missing\n");
    assert!(
        out.contains("c                nanopb_generator  ok — nanopb-0.4.9.3\n"),
        "{out}"
    );
}
