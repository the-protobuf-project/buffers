//! `buffers completion` (runs completion-bash, completion-unknown, help-completion).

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

#[test]
fn every_shell_gets_a_script_that_names_the_program() {
    for shell in ["bash", "zsh", "fish", "powershell"] {
        let dir = scratch();
        let (out, err, code) = parts(&run(dir.path(), &["completion", shell]));
        assert_eq!((err.as_str(), code), ("", 0), "{shell}");
        assert!(out.contains("buffers"), "{shell}");
        assert!(out.contains("generate"), "{shell} lacks the commands");
        assert!(out.contains("dry-run"), "{shell} lacks the flags");
    }
}

#[test]
fn an_unknown_shell_shows_the_group_help_and_succeeds() {
    let dir = scratch();
    let group = parts(&run(dir.path(), &["completion"]));
    assert_eq!(group.2, 0);
    assert!(
        group
            .0
            .contains("Generate the autocompletion script for buffers for the specified shell.")
    );
    assert_eq!(parts(&run(dir.path(), &["completion", "nosuch"])), group);
    assert_eq!(parts(&run(dir.path(), &["completion", "--help"])), group);
}

#[test]
fn a_shell_help_keeps_its_text_and_flag() {
    let dir = scratch();
    let (out, _, code) = parts(&run(dir.path(), &["completion", "bash", "--help"]));
    assert_eq!(code, 0);
    assert!(out.contains("Generate the autocompletion script for the bash shell."));
    assert!(out.contains("This script depends on the 'bash-completion' package."));
    assert!(out.contains("--no-descriptions"));
    assert!(out.contains("disable completion descriptions"));
}

#[test]
fn a_shell_takes_no_arguments() {
    let dir = scratch();
    let (out, err, code) = parts(&run(dir.path(), &["completion", "bash", "extra"]));
    assert_eq!(out, "");
    assert_eq!(
        err,
        "Error: unknown command \"extra\" for \"buffers completion bash\"\n"
    );
    assert_eq!(code, 1);
}

#[test]
fn no_descriptions_is_accepted() {
    let dir = scratch();
    let (_, _, code) = parts(&run(
        dir.path(),
        &["completion", "zsh", "--no-descriptions"],
    ));
    assert_eq!(code, 0);
}
