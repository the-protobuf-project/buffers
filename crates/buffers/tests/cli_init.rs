//! `buffers init` (runs init, init-existing, init-force, init-extra-arg).

use buffers::config::{FILE_NAME, STARTER};
use std::path::Path;
use std::process::{Command, Output};

/// The built binary, as an absolute path: Bazel gives it relative to the runfiles
/// root, and the command runs in another directory.
fn binary() -> std::path::PathBuf {
    std::path::absolute(env!("CARGO_BIN_EXE_buffers")).unwrap_or_else(|e| panic!("binary: {e}"))
}

/// Runs the built binary in `dir` with an empty directory as PATH, so that no
/// toolchain is found.
fn run(dir: &Path, args: &[&str]) -> Output {
    let nopath = dir.join("nopath");
    if let Err(e) = std::fs::create_dir_all(&nopath) {
        panic!("create nopath: {e}");
    }
    Command::new(binary())
        .args(args)
        .current_dir(dir)
        .env("PATH", &nopath)
        .env("NO_COLOR", "1")
        .output()
        .unwrap_or_else(|e| panic!("run buffers: {e}"))
}

/// The pieces of a run: stdout, stderr and the exit code.
fn parts(out: &Output) -> (String, String, i32) {
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

/// A fresh working directory.
fn scratch() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"))
}

/// Writes `body` as `name` in `dir`.
fn put(dir: &Path, name: &str, body: &str) {
    if let Err(e) = std::fs::write(dir.join(name), body) {
        panic!("write {name}: {e}");
    }
}

#[test]
fn writes_the_starter_config() {
    let dir = scratch();
    let (out, err, code) = parts(&run(dir.path(), &["init"]));
    assert_eq!(
        (out.as_str(), err.as_str(), code),
        ("wrote buffers.yaml\n", "", 0)
    );
    let body = std::fs::read_to_string(dir.path().join(FILE_NAME)).expect("read");
    assert_eq!(body, STARTER);
}

#[test]
fn refuses_to_overwrite_without_force() {
    let dir = scratch();
    put(dir.path(), FILE_NAME, "mine\n");
    let (out, err, code) = parts(&run(dir.path(), &["init"]));
    assert_eq!(out, "");
    assert_eq!(
        err,
        "Error: buffers.yaml already exists; pass --force to overwrite it\n"
    );
    assert_eq!(code, 1);
    let body = std::fs::read_to_string(dir.path().join(FILE_NAME)).expect("read");
    assert_eq!(body, "mine\n");
}

#[test]
fn force_overwrites() {
    let dir = scratch();
    put(dir.path(), FILE_NAME, "mine\n");
    let (out, _, code) = parts(&run(dir.path(), &["init", "--force"]));
    assert_eq!((out.as_str(), code), ("wrote buffers.yaml\n", 0));
    let body = std::fs::read_to_string(dir.path().join(FILE_NAME)).expect("read");
    assert_eq!(body, STARTER);
}

#[test]
fn force_takes_a_go_boolean() {
    let dir = scratch();
    put(dir.path(), FILE_NAME, "mine\n");
    for no in ["--force=false", "--force=0", "--force=F"] {
        let (_, err, code) = parts(&run(dir.path(), &["init", no]));
        assert_eq!(code, 1, "{no}");
        assert!(
            err.starts_with("Error: buffers.yaml already exists"),
            "{no}"
        );
    }
    for yes in ["--force=true", "--force=1", "--force=T", "--force=TRUE"] {
        let (_, _, code) = parts(&run(dir.path(), &["init", yes]));
        assert_eq!(code, 0, "{yes}");
    }
}

#[test]
fn extra_words_are_ignored() {
    let dir = scratch();
    let (out, _, code) = parts(&run(dir.path(), &["init", "foo"]));
    assert_eq!((out.as_str(), code), ("wrote buffers.yaml\n", 0));
}

#[test]
fn an_unwritable_target_is_reported_in_go_words() {
    let dir = scratch();
    if let Err(e) = std::fs::create_dir(dir.path().join(FILE_NAME)) {
        panic!("mkdir: {e}");
    }
    let (_, err, code) = parts(&run(dir.path(), &["init", "--force"]));
    assert_eq!(
        (err.as_str(), code),
        ("Error: open buffers.yaml: is a directory\n", 1)
    );
}
