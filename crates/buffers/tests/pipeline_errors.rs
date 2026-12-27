//! The ways a run fails before a target is asked: compile errors, editions and
//! a kiln that is missing or too old.

use buffers::cli::run;
use buffers::pipeline::KilnPipeline;
use buffers::pipeline::kiln;
use buffers_core::diag::{Diagnostic, Rule};
use buffers_core::targets::{Answer, Output, Rendered, Request, Target};
use std::path::Path;

/// A target that answers with one file naming what it was asked, and one warning.
fn fake(t: Target, r: &Request<'_>) -> Rendered {
    let content = format!(
        "{} lang={:?} langs={:?} module={:?} files={}\n",
        t.name(),
        r.lang,
        r.languages,
        r.go_module,
        r.schema.files.len()
    );
    let diag = Diagnostic {
        rule: Rule::Lint,
        node: "x.Y".into(),
        message: "fake".into(),
        hint: String::new(),
    };
    Ok(Answer {
        files: vec![Output {
            path: format!("{}.txt", t.name()),
            content,
        }],
        diags: vec![diag],
    })
}

const THING: &str =
    "syntax = \"proto3\";\npackage a.v1;\nmessage Thing {\n  string a = 1;\n  string b = 2;\n}\n";

/// A directory with a config and one proto. `extra` is added to the config.
fn project(extra: &str, proto: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let config = format!(
        "version: v1\nproto:\n  paths: [proto]\nout: out\nlock: buffers.lock\n{extra}generate:\n  - target: capnp\n  - target: ros\n"
    );
    write(d.path(), "buffers.yaml", &config);
    write(d.path(), "proto/a/v1/thing.proto", proto);
    d
}

fn write(root: &Path, rel: &str, body: &str) {
    let full = root.join(rel);
    if let Some(p) = full.parent() {
        std::fs::create_dir_all(p).unwrap_or_else(|e| panic!("mkdir: {e}"));
    }
    std::fs::write(&full, body).unwrap_or_else(|e| panic!("write: {e}"));
}

/// Runs `buffers ARGS -c CONFIG` with the real kiln and the fake target.
fn go(dir: &Path, args: &[&str]) -> (String, String, i32) {
    let k = kiln::locate().unwrap_or_else(|e| panic!("these tests run kiln: {e}"));
    go_with(
        &KilnPipeline {
            kiln: Some(k),
            renderer: fake,
        },
        dir,
        args,
    )
}

fn go_with(p: &KilnPipeline, dir: &Path, args: &[&str]) -> (String, String, i32) {
    let config = dir.join("buffers.yaml").to_string_lossy().into_owned();
    let mut argv: Vec<String> = args.iter().map(|a| (*a).to_string()).collect();
    argv.extend(["-c".to_string(), config]);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&argv, p, &mut out, &mut err);
    let at =
        |b: Vec<u8>| String::from_utf8_lossy(&b).replace(&dir.to_string_lossy().to_string(), "@");
    (at(out), at(err), code)
}

#[test]
fn a_compile_error_prints_the_shape_of_the_old_one_and_writes_nothing() {
    let d = project(
        "",
        "syntax = \"proto3\";\npackage a.v1;\nmessage A { string x = 1 }\n",
    );
    let (out, err, code) = go(d.path(), &["generate"]);
    assert_eq!((out.as_str(), code), ("", 1));
    assert_eq!(
        err,
        "Error: compile: a/v1/thing.proto:3:26: syntax error: expecting ';'\n"
    );
    assert!(!d.path().join("out").exists() && !d.path().join("buffers.lock").exists());
}

#[test]
fn edition_2023_is_accepted_and_2024_is_refused() {
    let body = "package a.v1;\nmessage A { string x = 1; }\n";
    let d = project("", &format!("edition = \"2023\";\n{body}"));
    assert_eq!(go(d.path(), &["generate"]).2, 0);
    let d = project("", &format!("edition = \"2024\";\n{body}"));
    let (_, err, code) = go(d.path(), &["generate"]);
    let want = "Error: compile: a/v1/thing.proto:1:11: edition value \"2024\" not recognized; should be one of [\"2023\"]\n";
    assert_eq!((err.as_str(), code), (want, 1));
}

/// A program that answers every call with `text`.
fn script(dir: &Path, text: &str) -> std::path::PathBuf {
    let at = dir.join("kiln");
    let body = dir.join("kiln.txt");
    std::fs::write(&body, format!("#!/bin/sh\necho '{text}'\n"))
        .unwrap_or_else(|e| panic!("write: {e}"));
    // Made by another process: see script() in nanopb_support.rs.
    let made = std::process::Command::new("install")
        .args(["-m", "755"])
        .arg(&body)
        .arg(&at)
        .status();
    assert!(made.is_ok_and(|s| s.success()));
    at
}

#[test]
fn a_kiln_older_than_0_4_4_stops_the_run_in_a_sentence() {
    let d = project("", THING);
    let bin = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let old = KilnPipeline {
        kiln: Some(script(bin.path(), "kiln 0.3.0")),
        renderer: fake,
    };
    let (_, err, code) = go_with(&old, d.path(), &["generate"]);
    assert_eq!(code, 1);
    assert!(
        err.starts_with("Error: kiln 0.3.0 is too old: buffers needs kiln 0.4.4 or newer"),
        "{err}"
    );
}

#[test]
fn input_errors_come_before_kiln_is_needed() {
    let d = project("", THING);
    std::fs::remove_dir_all(d.path().join("proto")).unwrap_or_else(|e| panic!("rm: {e}"));
    let nowhere = KilnPipeline {
        kiln: None,
        renderer: fake,
    };
    let (_, err, code) = go_with(&nowhere, d.path(), &["generate"]);
    assert_eq!(code, 1);
    assert!(
        err.starts_with("Error: scan @/proto: lstat @/proto: no such file or directory"),
        "{err}"
    );
}
