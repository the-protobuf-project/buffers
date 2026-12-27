//! `buffers doctor --strict` counts flatcc only when the config in effect asks for
//! C on the flatbuffers target.

use std::path::Path;
use std::process::Command;

/// Runs `doctor --strict` in `dir` with `bin` as the whole PATH.
fn strict(dir: &Path, bin: &Path) -> (String, i32) {
    let out = Command::new(std::path::absolute(env!("CARGO_BIN_EXE_buffers")).unwrap_or_default())
        .args(["doctor", "--strict"])
        .current_dir(dir)
        .env("PATH", bin)
        .output()
        .unwrap_or_else(|e| panic!("run buffers: {e}"));
    (
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

/// A project directory holding `config` as buffers.yaml (when given), and the
/// path of an empty directory to be the PATH.
fn project(config: Option<&str>) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let bin = dir.path().join("bin");
    std::fs::create_dir(&bin).unwrap_or_else(|e| panic!("mkdir: {e}"));
    if let Some(text) = config {
        std::fs::write(dir.path().join("buffers.yaml"), text)
            .unwrap_or_else(|e| panic!("write config: {e}"));
    }
    (dir, bin)
}

/// A config with one entry of `target` that lists `languages`.
fn config(target: &str, languages: &str) -> String {
    format!(
        "version: v1\nproto:\n  paths: [proto]\ngenerate:\n  - target: {target}\n    languages: {languages}\n"
    )
}

/// What `doctor --strict` says when `n` compilers are missing.
fn missing(n: u8) -> (String, i32) {
    (format!("Error: {n} compiler(s) missing\n"), 1)
}

#[test]
fn no_config_does_not_count_flatcc() {
    let (dir, bin) = project(None);
    assert_eq!(strict(dir.path(), &bin), missing(3));
}

#[test]
fn a_config_without_c_does_not_count_flatcc() {
    let (dir, bin) = project(Some(&config("flatbuffers", "[cpp, go]")));
    assert_eq!(strict(dir.path(), &bin), missing(3));
}

#[test]
fn a_config_with_c_counts_flatcc() {
    let (dir, bin) = project(Some(&config("flatbuffers", "[c]")));
    assert_eq!(strict(dir.path(), &bin), missing(4));
}

#[test]
fn c_on_another_target_does_not_count_flatcc() {
    let (dir, bin) = project(Some(&config("capnp", "[c]")));
    assert_eq!(strict(dir.path(), &bin), missing(3));
}

#[test]
fn a_present_flatcc_is_never_missing() {
    let (dir, bin) = project(Some(&config("flatbuffers", "[c]")));
    let tools = ["flatc", "capnp", "thrift", "flatcc"].map(String::from);
    let plugins = ["csharp", "go", "java", "rust", "ts"].map(|l| format!("capnpc-{l}"));
    for name in tools.iter().chain(plugins.iter()) {
        let text = dir.path().join("script.txt");
        std::fs::write(&text, "#!/bin/sh\necho v1\n").unwrap_or_default();
        // Made by another process: see script() in nanopb_support.rs.
        let made = Command::new("install")
            .args(["-m", "755"])
            .arg(&text)
            .arg(bin.join(name))
            .status();
        assert!(made.is_ok_and(|s| s.success()));
    }
    let (err, code) = strict(dir.path(), &bin);
    assert_eq!((err.as_str(), code), ("", 0));
}
