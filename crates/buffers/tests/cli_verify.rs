//! `buffers verify`: every path that does not need the compiled protos (runs
//! verify-nolock, verify-lock-off, verify-empty-lock, verify-malformed,
//! missing-config-verify, v-verify-multi).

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

const CONFIG: &str = "version: v1\nproto:\n  paths: [proto]\nout: out\nlock: buffers.lock\ngenerate:\n  - target: capnp\n";

/// A valid ledger of one message.
const LOCK: &str = "version: 1\nmessages:\n  - message: a.B\n    fields:\n      - number: 1\n        ordinal: 0\n        name: x\n";

/// Runs verify in a directory holding the given files and returns the parts.
fn verify(files: &[(&str, &str)], extra: &[&str]) -> (String, String, i32) {
    let dir = scratch();
    for (name, body) in files {
        put(dir.path(), name, body);
    }
    let mut args = vec!["verify"];
    args.extend_from_slice(extra);
    parts(&run(dir.path(), &args))
}

#[test]
fn a_missing_config_is_a_read_error() {
    let (out, err, code) = verify(&[], &[]);
    let want = "Error: read buffers.yaml: open buffers.yaml: no such file or directory\n";
    assert_eq!((out.as_str(), err.as_str(), code), ("", want, 1));
    let (_, err, _) = verify(&[], &["--config", "nosuch.yaml"]);
    assert_eq!(
        err,
        "Error: read nosuch.yaml: open nosuch.yaml: no such file or directory\n"
    );
    let (_, err, _) = verify(&[("c.yaml", CONFIG)], &["-c", "c.yaml"]);
    assert!(err.contains("does not exist yet — run `buffers generate` and commit it"));
}

#[test]
fn an_invalid_config_lists_every_problem() {
    let (_, err, code) = verify(&[("buffers.yaml", "version: v2\ngenerate: []\n")], &[]);
    assert_eq!(code, 1);
    assert_eq!(
        err,
        "Error: buffers.yaml: 3 problem(s):\n  - generate is empty; name at least one target to render\n  - proto needs either paths (directories of .proto files) or descriptor_set (a prebuilt FileDescriptorSet)\n  - version \"v2\" is not supported by this build (expected \"v1\")\n"
    );
}

#[test]
fn a_missing_ledger_says_to_generate_it() {
    let (out, err, code) = verify(&[("buffers.yaml", CONFIG)], &[]);
    let want = "Error: buffers.lock does not exist yet — run `buffers generate` and commit it\n";
    assert_eq!((out.as_str(), err.as_str(), code), ("", want, 1));
}

#[test]
fn a_config_without_a_ledger_has_nothing_to_verify() {
    let config = CONFIG.replace("lock: buffers.lock\n", "");
    let (_, err, code) = verify(&[("buffers.yaml", &config)], &[]);
    assert_eq!(code, 1);
    assert_eq!(
        err,
        "Error: this config disables the ordinal ledger (lock: is empty), so there is nothing to verify.\n    Set `lock: buffers.lock` and commit the file to make slot stability checkable\n"
    );
}

#[test]
fn an_empty_ledger_is_a_parse_error() {
    let (_, err, code) = verify(&[("buffers.yaml", CONFIG), ("buffers.lock", "")], &[]);
    assert_eq!(
        (err.as_str(), code),
        ("Error: parse buffers.lock: EOF\n", 1)
    );
}

#[test]
fn a_ledger_of_another_version_is_refused() {
    let (_, err, code) = verify(
        &[("buffers.yaml", CONFIG), ("buffers.lock", "version: 9\n")],
        &[],
    );
    assert_eq!(code, 1);
    assert!(err.starts_with("Error: parse buffers.lock: ledger version 9 is not supported"));
}

#[test]
fn a_directory_as_the_ledger_is_a_read_error() {
    let dir = scratch();
    put(dir.path(), "buffers.yaml", CONFIG);
    if let Err(e) = std::fs::create_dir(dir.path().join("buffers.lock")) {
        panic!("mkdir: {e}");
    }
    let (_, err, code) = parts(&run(dir.path(), &["verify"]));
    assert_eq!(
        (err.as_str(), code),
        ("Error: read buffers.lock: is a directory\n", 1)
    );
}

#[test]
fn a_good_ledger_reaches_the_pipeline() {
    let (out, err, code) = verify(&[("buffers.yaml", CONFIG), ("buffers.lock", LOCK)], &[]);
    assert_eq!(
        (out.as_str(), err.as_str(), code),
        (
            "",
            "Error: scan proto: lstat proto: no such file or directory\n",
            1
        )
    );
}
