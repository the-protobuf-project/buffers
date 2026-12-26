//! The `Error: ` line and exit code of a bad command line: unknown flags,
//! commands and flag values (runs unknown-*, v-* flag rules of the baseline).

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
fn unknown_flag_and_command_errors_use_cobras_words() {
    let cases: [(&[&str], &str); 8] = [
        (&["--bogus"], "Error: unknown flag: --bogus\n"),
        (&["generate", "--bogus"], "Error: unknown flag: --bogus\n"),
        (&["-x"], "Error: unknown shorthand flag: 'x' in -x\n"),
        (
            &["generate", "-v"],
            "Error: unknown shorthand flag: 'v' in -v\n",
        ),
        (&["verify", "--dry-run"], "Error: unknown flag: --dry-run\n"),
        (&["init", "--version"], "Error: unknown flag: --version\n"),
        (&["-c", "x"], "Error: unknown shorthand flag: 'c' in -c\n"),
        (
            &["bogus"],
            "Error: unknown command \"bogus\" for \"buffers\"\nRun 'buffers --help' for usage.\n",
        ),
    ];
    for (args, want) in cases {
        let (out, err, code) = go(args);
        assert_eq!(
            (out.as_str(), err.as_str(), code),
            ("", want, 1),
            "{args:?}"
        );
    }
}

#[test]
fn a_mistyped_command_gets_a_suggestion() {
    let (_, err, code) = go(&["generat"]);
    assert_eq!(code, 1);
    assert_eq!(
        err,
        "Error: unknown command \"generat\" for \"buffers\"\n\nDid you mean this?\n\tgenerate\n\nRun 'buffers --help' for usage.\n"
    );
    assert!(!go(&["hel"]).1.contains("Did you mean"));
}

#[test]
fn flag_value_errors_use_pflags_words() {
    let cases: [(&[&str], &str); 6] = [
        (
            &["generate", "-t"],
            "Error: flag needs an argument: 't' in -t\n",
        ),
        (
            &["generate", "--config"],
            "Error: flag needs an argument: --config\n",
        ),
        (
            &["generate", "-c"],
            "Error: flag needs an argument: 'c' in -c\n",
        ),
        (
            &["generate", "--lang=go", "--target"],
            "Error: flag needs an argument: --target\n",
        ),
        (
            &["generate", "--dry-run=foo"],
            "Error: invalid argument \"foo\" for \"--dry-run\" flag: strconv.ParseBool: parsing \"foo\": invalid syntax\n",
        ),
        (
            &["doctor", "--strict=x"],
            "Error: invalid argument \"x\" for \"--strict\" flag: strconv.ParseBool: parsing \"x\": invalid syntax\n",
        ),
    ];
    for (args, want) in cases {
        let (out, err, code) = go(args);
        assert_eq!(
            (out.as_str(), err.as_str(), code),
            ("", want, 1),
            "{args:?}"
        );
    }
}

#[test]
fn extra_words_after_a_command_are_ignored() {
    let (out, _, code) = go(&["init", "foo"]);
    assert_eq!((out.as_str(), code), ("wrote buffers.yaml\n", 0));
}
