//! `buffers generate`: flags, config loading and entry selection, everything
//! before the pipeline (runs generate-config-*, generate-target*, v-* configs).

use std::path::Path;
use std::process::{Command, Output};

/// What a valid config reaches while no proto directory exists.
const SCAN: &str = "Error: scan proto: lstat proto: no such file or directory\n";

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

const CONFIG: &str = "version: v1\nproto:\n  paths: [proto]\nout: out\ngenerate:\n  - target: flatbuffers\n  - target: capnp\n  - target: ros\n";

/// Runs generate with the given extra arguments next to a valid config.
fn generate(extra: &[&str]) -> (String, String, i32) {
    let dir = scratch();
    put(dir.path(), "buffers.yaml", CONFIG);
    let mut args = vec!["generate"];
    args.extend_from_slice(extra);
    parts(&run(dir.path(), &args))
}

/// The error line of a run that must have failed with exit code 1.
fn failure(extra: &[&str]) -> String {
    let (out, err, code) = generate(extra);
    assert_eq!((out.as_str(), code), ("", 1), "{extra:?}");
    err
}

#[test]
fn a_valid_config_reaches_the_pipeline() {
    assert_eq!(failure(&[]), SCAN);
    assert_eq!(failure(&["--dry-run"]), SCAN);
    assert_eq!(failure(&["--lang", "go"]), SCAN);
}

#[test]
fn the_config_flag_names_the_file_in_both_forms() {
    let dir = scratch();
    put(dir.path(), "other.yaml", CONFIG);
    for args in [
        &["generate", "--config", "other.yaml"][..],
        &["generate", "-c", "other.yaml"],
        &["generate", "--config=other.yaml"],
        &["generate", "-c=other.yaml"],
        &["generate", "-cother.yaml"],
        &["--config=other.yaml", "generate"],
    ] {
        let (_, err, code) = parts(&run(dir.path(), args));
        assert_eq!((err.as_str(), code), (SCAN, 1), "{args:?}");
    }
}

#[test]
fn a_missing_or_unreadable_config_is_a_read_error() {
    let dir = scratch();
    let (_, err, code) = parts(&run(dir.path(), &["generate"]));
    let want = "Error: read buffers.yaml: open buffers.yaml: no such file or directory\n";
    assert_eq!((err.as_str(), code), (want, 1));
    let (_, err, _) = parts(&run(dir.path(), &["generate", "--config", "nosuch.yaml"]));
    assert_eq!(
        err,
        "Error: read nosuch.yaml: open nosuch.yaml: no such file or directory\n"
    );
    let (_, err, _) = parts(&run(dir.path(), &["generate", "-c", "."]));
    assert_eq!(err, "Error: read .: read .: is a directory\n");
}

#[test]
fn the_last_config_flag_wins() {
    let dir = scratch();
    put(dir.path(), "other.yaml", CONFIG);
    let args = ["generate", "-c", "nosuch.yaml", "-c", "other.yaml"];
    let (_, err, _) = parts(&run(dir.path(), &args));
    assert_eq!(err, SCAN);
}

#[test]
fn a_target_without_an_entry_is_named_before_the_pipeline_runs() {
    assert_eq!(
        failure(&["--target", "nosuch"]),
        "Error: no generate entry for target(s): nosuch\n"
    );
    assert_eq!(
        failure(&["-t", "zed,capnp,alpha"]),
        "Error: no generate entry for target(s): alpha, zed\n"
    );
    assert_eq!(
        failure(&["-t", "b", "-t", "a"]),
        "Error: no generate entry for target(s): a, b\n"
    );
    assert_eq!(
        failure(&["-t", "a,,b"]),
        "Error: no generate entry for target(s): , a, b\n"
    );
    assert_eq!(
        failure(&["-t", "a, b"]),
        "Error: no generate entry for target(s):  b, a\n"
    );
    assert_eq!(
        failure(&["-t", "\"a,b\""]),
        "Error: no generate entry for target(s): a,b\n"
    );
}

#[test]
fn known_targets_and_an_empty_list_reach_the_pipeline() {
    for args in [
        &["-t", "capnp,ros"][..],
        &["--target=capnp", "-t", "ros"],
        &["-t", ""],
        &["-t", "ros,ros"],
    ] {
        assert_eq!(failure(args), SCAN, "{args:?}");
    }
}

#[test]
fn the_flags_of_generate_belong_to_it_alone() {
    let (_, err, code) = generate(&["--force"]);
    assert_eq!((err.as_str(), code), ("Error: unknown flag: --force\n", 1));
    let dir = scratch();
    put(dir.path(), "buffers.yaml", CONFIG);
    for flag in ["--lang", "-t", "--dry-run"] {
        let (_, err, _) = parts(&run(dir.path(), &["verify", flag, "x"]));
        assert!(err.starts_with("Error: unknown "), "{flag}: {err}");
    }
}

#[test]
fn a_boolean_flag_takes_only_a_value_joined_by_an_equals_sign() {
    assert_eq!(failure(&["--dry-run=false"]), SCAN);
    assert_eq!(failure(&["--dry-run", "false"]), SCAN);
    let err = failure(&["--dry-run="]);
    assert!(err.contains("strconv.ParseBool: parsing \"\": invalid syntax"));
}

#[test]
fn config_errors_come_before_everything_else() {
    let dir = scratch();
    put(
        dir.path(),
        "buffers.yaml",
        "version: v1\nproto:\n  paths: [proto]\ngenerate:\n  - target: capnp\n  - target: capnp\n",
    );
    let (_, err, code) = parts(&run(dir.path(), &["generate", "-t", "nosuch"]));
    assert_eq!(code, 1);
    assert_eq!(
        err,
        "Error: buffers.yaml: 1 problem(s):\n  - generate[1] writes to \"capnp\", which another entry already claims\n"
    );
}
