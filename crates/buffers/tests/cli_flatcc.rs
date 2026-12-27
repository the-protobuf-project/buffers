//! `buffers generate` with C: `--lang c` alone and `languages: [c]` alone both
//! run flatcc, here a stand-in that records how it was called.

use std::path::Path;
use std::process::Command;

const PROTO: &str = "syntax = \"proto3\";\npackage p.v1;\nmessage M { string name = 1; }\n";

/// A project with one flatbuffers entry, and a PATH holding a fake flatcc.
fn project(entry: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let w = |name: &str, body: &str| {
        let path = dir.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap_or(dir.path())).unwrap_or_default();
        std::fs::write(&path, body).unwrap_or_else(|e| panic!("write {name}: {e}"));
    };
    w("proto/p/v1/p.proto", PROTO);
    w(
        "buffers.yaml",
        &format!(
            "version: v1\nproto:\n  paths: [proto]\nout: out\ngenerate:\n  - target: flatbuffers\n{entry}"
        ),
    );
    let bin = dir.path().join("bin");
    let script = "#!/bin/sh\necho \"$@\" > \"$0.args\"\nexit 0\n";
    w("bin/flatcc.txt", script);
    // Made by another process: see script() in nanopb_support.rs.
    let made = Command::new("install")
        .args(["-m", "755"])
        .arg(bin.join("flatcc.txt"))
        .arg(bin.join("flatcc"))
        .status();
    assert!(made.is_ok_and(|s| s.success()));
    (dir, bin)
}

/// Runs generate in `dir` with only `bin` on PATH; returns stderr and the code.
fn generate(dir: &Path, bin: &Path, extra: &[&str]) -> (String, i32) {
    // Under Bazel KILN is relative to the runfiles; the binary runs in `dir`.
    let kiln = std::env::var_os("KILN").map(|k| std::path::absolute(k).unwrap_or_default());
    let mut cmd =
        Command::new(std::path::absolute(env!("CARGO_BIN_EXE_buffers")).unwrap_or_default());
    if let Some(k) = kiln {
        cmd.env("KILN", k);
    }
    let out = cmd
        .arg("generate")
        .args(extra)
        .current_dir(dir)
        .env("PATH", bin)
        .env("NO_COLOR", "1")
        .output()
        .unwrap_or_else(|e| panic!("run buffers: {e}"));
    (
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

/// What the fake flatcc was called with, if it ran.
fn called(bin: &Path) -> Option<String> {
    std::fs::read_to_string(bin.join("flatcc.args")).ok()
}

#[test]
fn lang_c_alone_runs_flatcc() {
    let (dir, bin) = project("");
    let (err, code) = generate(dir.path(), &bin, &["--lang", "c"]);
    assert_eq!((err.as_str(), code), ("", 0));
    let args = called(&bin).expect("flatcc ran");
    assert!(args.starts_with("-a -I "), "{args}");
    assert!(args.trim_end().ends_with("p/v1/p.fbs"), "{args}");
}

#[test]
fn languages_c_alone_runs_flatcc() {
    let (dir, bin) = project("    languages: [c]\n");
    let (err, code) = generate(dir.path(), &bin, &[]);
    assert_eq!((err.as_str(), code), ("", 0));
    assert!(called(&bin).is_some(), "flatcc did not run");
}

#[test]
fn an_unknown_language_is_still_refused_with_flatcs_list() {
    let (dir, bin) = project("    languages: [cobol]\n");
    let (err, code) = generate(dir.path(), &bin, &[]);
    assert_eq!(code, 1);
    assert!(
        err.contains("flatbuffers cannot emit \"cobol\"; flatc supports: cpp,"),
        "{err}"
    );
    assert!(called(&bin).is_none());
}
