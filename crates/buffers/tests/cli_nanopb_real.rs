//! The real nanopb over the recorded case: `buffers generate` writes the C, cc
//! compiles it, and the program decodes and encodes a message. The bytes it reads
//! are those protoc wrote from `tests/nanopb/bounded.txtpb`, kept in
//! `tests/nanopb/bounded.binpb`, so an encoder that is not nanopb is the judge.
//!
//! A missing nanopb_generator or cc fails the test when BUFFERS_REQUIRE_TOOLCHAINS=1
//! and is named in one line otherwise. NANOPB_INCLUDE names the directory of nanopb's
//! C library (pb.h, pb_decode.c); without it only the C is generated. With a protoc on
//! PATH the kept bytes are checked against it as well.

#[path = "nanopb_support.rs"]
mod nanopb_support;

use nanopb_support::{read_tree, run_on, write};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The message of the case that has every bounded field.
const MESSAGE: &str = "probe.bounds.v1.Bounded";

/// A path below the crates directory, as an absolute one.
fn crates(rel: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
    std::path::absolute(path).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// Finds a program on PATH, by the rules above.
fn tool(name: &str, needed: bool) -> bool {
    let path = std::env::var_os("PATH").unwrap_or_default();
    if std::env::split_paths(&path).any(|d| d.join(name).is_file()) {
        return true;
    }
    let require = std::env::var("BUFFERS_REQUIRE_TOOLCHAINS").is_ok_and(|v| v == "1");
    assert!(!(needed && require), "{name} is not on PATH");
    println!("skipped: {name} is not on PATH");
    false
}

/// Runs a program with these bytes on stdin.
fn feed(program: &Path, args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("run {}: {e}", program.display()));
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input);
    }
    child
        .wait_with_output()
        .unwrap_or_else(|e| panic!("wait: {e}"))
}

/// Generates the C of the case into `dir` and checks which files there are.
fn generate(dir: &Path) {
    let case = crates("protoc-gen-buffers/testdata/bounds-nanopb");
    let text = format!(
        "version: v1\nproto:\n  paths: ['{0}/proto']\n  imports: ['{0}/imports']\nout: out\ngenerate:\n  - target: nanopb\n    languages: [c]\n",
        case.display()
    );
    write(&dir.join("buffers.yaml"), &text);
    let path = std::env::var_os("PATH").unwrap_or_default();
    let (_, err, code) = run_on(dir, &path, &["generate"]);
    assert_eq!(code, 0, "{err}");
    let files = read_tree(dir);
    let headers: Vec<&str> = files
        .keys()
        .filter_map(|f| f.strip_prefix("out/nanopb-c/")?.strip_suffix(".pb.h"))
        .collect();
    let want = [
        "google/protobuf/duration",
        "google/protobuf/field_mask",
        "google/protobuf/timestamp",
        "google/protobuf/wrappers",
        "probe/bounds/v1/bounds",
        "probe/shared/v1/shared",
    ];
    assert_eq!(headers, want);
}

/// Compiles the C, nanopb's library and the program with every warning an error.
fn build(dir: &Path, library: &str) -> PathBuf {
    let program = dir.join("roundtrip");
    let generated = read_tree(dir);
    let sources = generated.keys().filter(|f| f.ends_with(".pb.c"));
    let library = std::path::absolute(library).unwrap_or_default();
    let out = Command::new("cc")
        .current_dir(dir)
        .args([
            "-std=c11",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-Iout/nanopb-c",
            "-I",
        ])
        .arg(&library)
        .arg("-o")
        .arg(&program)
        .arg(crates("buffers/tests/nanopb/roundtrip.c"))
        .args(sources)
        .args(["pb_common.c", "pb_encode.c", "pb_decode.c"].map(|f| library.join(f)))
        .output()
        .unwrap_or_else(|e| panic!("run cc: {e}"));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    program
}

/// The kept bytes, checked against protoc when there is one: it writes them from the
/// text, and reads the text back from them.
fn expected() -> Vec<u8> {
    let read = |name: &str| {
        let path = crates("buffers/tests/nanopb").join(name);
        std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    let (text, bytes) = (read("bounded.txtpb"), read("bounded.binpb"));
    if tool("protoc", false) {
        let case = crates("protoc-gen-buffers/testdata/bounds-nanopb");
        let roots = ["proto", "imports"].map(|d| format!("-I{}", case.join(d).display()));
        let ask = |what: &str, input: &[u8]| {
            let what = format!("--{what}={MESSAGE}");
            let args = [&roots[0], &roots[1], &what, "probe/bounds/v1/bounds.proto"];
            let out = feed(Path::new("protoc"), &args, input);
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            out.stdout
        };
        assert!(ask("encode", &text) == bytes, "protoc writes other bytes");
        assert!(ask("decode", &bytes) == text, "protoc reads another text");
    }
    bytes
}

#[test]
fn the_generated_c_reads_and_writes_the_bytes_of_protoc_and_keeps_the_bounds() {
    if !tool("nanopb_generator", true) || !tool("cc", true) {
        return;
    }
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    generate(dir.path());
    let Ok(library) = std::env::var("NANOPB_INCLUDE") else {
        println!("skipped: NANOPB_INCLUDE is not set");
        return;
    };
    let program = build(dir.path(), &library);
    let bytes = expected();
    let out = feed(&program, &[], &bytes);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!((err.as_ref(), out.status.code()), ("", Some(0)));
    assert!(out.stdout == bytes, "nanopb writes other bytes");

    // One element or byte more than the bound, or fewer than a fixed length.
    let field = |tag: u8, len: u8| [vec![tag, len], vec![b'a'; len.into()]].concat();
    for (what, input) in [
        ("a string of 33 bytes", field(0x0a, 33)),
        ("bytes of 17", field(0x1a, 17)),
        ("fixed bytes of 31", field(0x22, 31)),
        ("a list of 11", field(0x2a, 11)),
        ("a fixed list of 2", field(0x32, 8)),
    ] {
        let out = feed(&program, &[], &input);
        assert_eq!(out.status.code(), Some(3), "{what} was accepted");
    }
}
