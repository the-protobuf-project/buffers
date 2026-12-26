//! The shell around every command: version, help, unknown commands and flags,
//! and the `Error: ` line with its exit code (runs version*, help-*,
//! unknown-* of the recorded baseline).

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

/// Runs in a fresh directory and returns the parts.
fn go(args: &[&str]) -> (String, String, i32) {
    let dir = scratch();
    parts(&run(dir.path(), args))
}

#[test]
fn version_flags_print_the_version() {
    for args in [
        &["--version"][..],
        &["-v"],
        &["-v", "extra"],
        &["--version", "x"],
    ] {
        assert_eq!(go(args), ("buffers version dev\n".into(), String::new(), 0));
    }
}

#[test]
fn version_is_not_a_command() {
    let (out, err, code) = go(&["version"]);
    assert_eq!((out.as_str(), code), ("", 1));
    assert_eq!(
        err,
        "Error: unknown command \"version\" for \"buffers\"\nRun 'buffers --help' for usage.\n"
    );
}

#[test]
fn bare_command_and_help_forms_show_the_same_text() {
    let none = go(&[]);
    assert_eq!(none.2, 0);
    assert!(
        none.0
            .starts_with("buffers converts AIP-annotated protobuf")
    );
    for args in [
        &["--help"][..],
        &["-h"],
        &["help"],
        &["--"],
        &["-h", "generate"],
    ] {
        assert_eq!(go(args), none, "{args:?}");
    }
}

#[test]
fn help_lists_every_command_and_flag_of_the_root() {
    let (out, _, _) = go(&["--help"]);
    for word in [
        "completion",
        "doctor",
        "generate",
        "help",
        "init",
        "targets",
        "verify",
        "-h, --help",
        "-v, --version",
        "Usage:",
        "Available Commands:",
    ] {
        assert!(out.contains(word), "root help lacks {word}");
    }
}

#[test]
fn help_of_a_command_keeps_its_flags_and_sentences() {
    let (out, err, code) = go(&["generate", "--help"]);
    assert_eq!((err.as_str(), code), ("", 0));
    for word in [
        "Compiles the protos, renders each target in buffers.yaml",
        "buffers generate [flags]",
        "-c, --config",
        "path to buffers.yaml (default \"buffers.yaml\")",
        "--dry-run",
        "report what would be written without writing it",
        "--lang",
        "also compile the emitted schema into this language, overriding the config's languages",
        "-t, --target",
        "render only these targets (default: every entry in the config)",
    ] {
        assert!(out.contains(word), "generate help lacks {word}");
    }
    assert_eq!(go(&["help", "generate"]), go(&["generate", "-h"]));
    assert_eq!(go(&["help", "generate", "init"]).0, out);
}

#[test]
fn help_of_the_other_commands_names_their_flags() {
    for (args, words) in [
        (
            &["verify", "--help"][..],
            &["-c, --config", "Run it in CI."][..],
        ),
        (
            &["init", "--help"],
            &["--force", "overwrite an existing config"],
        ),
        (&["doctor", "--help"], &["--strict", "for a CI preflight"]),
        (
            &["targets", "--help"],
            &["List the targets, their languages"],
        ),
        (&["help", "help"], &["Help provides help for any command"]),
        (
            &["completion", "--help"],
            &["bash", "fish", "powershell", "zsh"],
        ),
    ] {
        let (out, _, code) = go(args);
        assert_eq!(code, 0, "{args:?}");
        for w in words {
            assert!(out.contains(w), "{args:?} lacks {w}");
        }
    }
}

#[test]
fn unknown_help_topic_goes_to_stderr_and_succeeds() {
    let (out, err, code) = go(&["help", "bogus"]);
    assert_eq!((out.as_str(), code), ("", 0));
    assert!(err.starts_with("Unknown help topic [`bogus`]\nUsage:\n  buffers [command]\n"));
    assert!(err.contains("Available Commands:\n  completion  "));
}
