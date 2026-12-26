//! Spellings of a file in `generate:` that Go cleaned. The old tool kept the
//! spelling as written: in the `source:` line of the header, in the Cap'n Proto
//! file id and in the name of the output file, and wrote the same ledger. The
//! texts were measured on the old binary.

use buffers::cli::run;
use buffers::pipeline::KilnPipeline;
use std::path::Path;

/// Writes the files and the config under a new directory and runs `buffers ARGS`
/// over it with kiln. The config names its paths relative to its own directory.
/// It returns stdout and stderr with the directory made `@`, the exit code and
/// the directory.
fn go(
    files: &[(&str, &str)],
    config: &str,
    args: &[&str],
) -> (String, String, i32, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let here = dir.path().to_string_lossy().into_owned();
    for (name, text) in files {
        let at = dir.path().join(name);
        std::fs::create_dir_all(at.parent().unwrap_or(dir.path()))
            .unwrap_or_else(|e| panic!("mkdir: {e}"));
        std::fs::write(&at, text).unwrap_or_else(|e| panic!("write: {e}"));
    }
    let cfg = dir.path().join("buffers.yaml");
    std::fs::write(&cfg, config).unwrap_or_else(|e| panic!("config: {e}"));
    let mut argv: Vec<String> = args.iter().map(|a| (*a).to_string()).collect();
    argv.extend(["-c".to_string(), cfg.to_string_lossy().into_owned()]);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&argv, &KilnPipeline::default(), &mut out, &mut err);
    let at = |b: Vec<u8>| String::from_utf8_lossy(&b).replace(&here, "@");
    (at(out), at(err), code, dir)
}

/// What a file under the directory holds.
fn read(dir: &Path, rel: &str) -> String {
    std::fs::read_to_string(dir.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

const PROTO: &str = "syntax = \"proto3\";\npackage a.b;\noption go_package = \"example.com/a/b\";\nmessage M { string s = 1; }\n";

/// The ledger of PROTO, after its comments.
const LEDGER: &str = "version: 1\nmessages:\n  - message: a.b.M\n    fields:\n      - number: 1\n        ordinal: 0\n        name: s\n";

/// A config that generates capnp from one spelling.
fn config(spelling: &str) -> String {
    format!(
        "version: v1\nproto:\n  paths: [proto]\n  generate: [\"{spelling}\"]\nout: out\nlock: buffers.lock\ngenerate:\n  - target: capnp\n"
    )
}

/// Spelling, the file written for it, its id.
const SPELLINGS: [(&str, &str, &str); 7] = [
    ("a/b.proto", "capnp/a/b.capnp", "@0xba235610875b81a6;"),
    ("./a/b.proto", "capnp/a/b.capnp", "@0xb391c0e1ed580dd1;"),
    ("a//b.proto", "capnp/a/b.capnp", "@0xa7b83cdc192b888e;"),
    ("a/c/../b.proto", "capnp/a/b.capnp", "@0x83ebf84353a37fdd;"),
    (
        "a/b.proto/",
        "capnp/a/b.proto/.capnp",
        "@0xf072bcd54de150d2;",
    ),
    ("/a/b.proto", "capnp/a/b.capnp", "@0xd6e36cc1a89312fd;"),
    (
        "../proto/a/b.proto",
        "proto/a/b.capnp",
        "@0x954bbc4142209d7d;",
    ),
];

#[test]
fn a_spelling_is_kept_in_the_header_the_id_and_the_file_name() {
    for (spelling, file, id) in SPELLINGS {
        let (out, err, code, dir) = go(
            &[("proto/a/b.proto", PROTO)],
            &config(spelling),
            &["generate"],
        );
        assert_eq!((err.as_str(), code), ("", 0), "{spelling}");
        assert_eq!(out, "capnp        -> @/out/capnp (1 files)\n", "{spelling}");
        let text = read(dir.path(), &format!("out/{file}"));
        assert_eq!(text.lines().next(), Some(id), "{spelling}");
        assert_eq!(
            text.lines().nth(6),
            Some(format!("# source: {spelling}").as_str()),
            "{spelling}"
        );
        let lock = read(dir.path(), "buffers.lock");
        assert!(lock.ends_with(LEDGER), "{spelling}: {lock}");
    }
}

#[test]
fn an_import_of_a_spelled_file_keeps_its_clean_name() {
    let c = "syntax = \"proto3\";\npackage a.b;\noption go_package = \"example.com/a/b\";\nimport \"a/b.proto\";\nmessage N { M m = 1; }\n";
    let files = [("proto/a/b.proto", PROTO), ("proto/a/c.proto", c)];
    let (out, err, code, dir) = go(&files, &config("./a/c.proto"), &["generate"]);
    assert_eq!((err.as_str(), code), ("", 0));
    assert_eq!(out, "capnp        -> @/out/capnp (1 files)\n");
    let text = read(dir.path(), "out/capnp/a/c.capnp");
    assert_eq!(text.lines().nth(6), Some("# source: ./a/c.proto"));
    assert!(text.contains("using B = import \"/a/b.capnp\";"), "{text}");
}

#[test]
fn a_name_that_is_no_file_below_a_root_is_refused_as_before() {
    let (out, err, code, _dir) = go(
        &[("proto/a/b.proto", PROTO)],
        &config("proto/a/b.proto"),
        &["generate"],
    );
    assert_eq!((out.as_str(), code), ("", 1));
    assert_eq!(
        err,
        "Error: compile: open @/proto/proto/a/b.proto: no such file or directory\n"
    );
}
