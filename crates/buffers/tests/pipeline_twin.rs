//! Two spellings of one proto in `proto.generate`. The old tool took them for
//! two files that declare the same symbols and refused with the duplicate
//! symbol error of its compiler, as `compile: ` and its text. Which spelling it
//! names as the file in error is not fixed (it is the one listed first in most
//! runs); the port names the one listed first. The texts were measured on the
//! old binary.

use buffers::cli::run;
use buffers::pipeline::KilnPipeline;

/// A proto with two top-level symbols.
const PROTO: &str = "syntax = \"proto3\";\npackage p;\noption go_package = \"example.com/a\";\nmessage B {}\nenum E { X = 0; }\n";

/// What `generate` says and its code, for `generate: LIST` over one proto.
fn generate(list: &str) -> (String, String, i32) {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let proto = dir.path().join("proto/a/b.proto");
    std::fs::create_dir_all(proto.parent().unwrap_or(dir.path()))
        .unwrap_or_else(|e| panic!("mkdir: {e}"));
    std::fs::write(&proto, PROTO).unwrap_or_else(|e| panic!("write: {e}"));
    let cfg = dir.path().join("buffers.yaml");
    let text = format!(
        "version: v1\nproto:\n  paths: [proto]\n  generate: {list}\nout: out\nlock: buffers.lock\ngenerate:\n  - target: capnp\n"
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

#[test]
fn two_spellings_of_one_file_are_a_duplicate_symbol() {
    for (list, file, other) in [
        ("[a/b.proto, ./a/b.proto]", "a/b.proto", "./a/b.proto"),
        ("[./a/b.proto, a/b.proto]", "./a/b.proto", "a/b.proto"),
        ("[a//b.proto, a/b.proto]", "a//b.proto", "a/b.proto"),
        ("[x/../a/b.proto, a/b.proto]", "x/../a/b.proto", "a/b.proto"),
    ] {
        let want =
            format!("Error: compile: {file}:4:9: symbol \"p.B\" already defined at {other}:4:9\n");
        assert_eq!(generate(list), (String::new(), want, 1), "{list}");
    }
}

#[test]
fn one_spelling_listed_twice_or_alone_is_fine() {
    for list in ["[a/b.proto, a/b.proto]", "[./a/b.proto]"] {
        let (out, err, code) = generate(list);
        assert_eq!((err.as_str(), code), ("", 0), "{list}");
        assert!(out.contains("capnp"), "{out}");
    }
}
