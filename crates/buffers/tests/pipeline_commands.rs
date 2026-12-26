//! Each command of `buffers` over protos compiled by kiln, with a fake answer
//! in the place of the targets: files, ledger, warnings and exit codes.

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
fn generate_writes_the_files_the_ledger_and_the_warnings() {
    let d = project("", THING);
    let (out, err, code) = go(d.path(), &["generate"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        out,
        format!(
            "{:<12} -> @/out/capnp (1 files)\n{:<12} -> @/out/ros (1 files)\n",
            "capnp", "ros"
        )
    );
    assert_eq!(err.matches("warning: lint: x.Y: fake").count(), 2, "{err}");
    let capnp = std::fs::read_to_string(d.path().join("out/capnp/capnp.txt")).unwrap_or_default();
    assert_eq!(capnp, "capnp lang=\"\" langs=[] module=\"\" files=1\n");
    let lock = std::fs::read_to_string(d.path().join("buffers.lock")).unwrap_or_default();
    assert!(lock.contains("a.v1.Thing"), "{lock}");
}

#[test]
fn a_dry_run_names_what_it_would_write_and_writes_nothing() {
    let d = project("", THING);
    let (out, _, code) = go(d.path(), &["generate", "--dry-run"]);
    assert_eq!(code, 0);
    assert!(
        out.contains("  would write @/out/capnp/capnp.txt ("),
        "{out}"
    );
    assert!(out.contains("  would write @/buffers.lock ("), "{out}");
    assert!(
        out.ends_with("\ndry run: 2 files would be written\n"),
        "{out}"
    );
    assert!(!d.path().join("out").exists() && !d.path().join("buffers.lock").exists());
}

#[test]
fn target_selects_the_entries_and_lang_is_what_the_target_is_asked() {
    let d = project("", THING);
    let (out, _, code) = go(
        d.path(),
        &["generate", "--target", "ros", "--lang", "kotlin"],
    );
    assert_eq!(code, 0);
    assert!(
        out.starts_with(&format!("{:<12} -> @/out/ros (1 files)\n", "ros")),
        "{out}"
    );
    assert!(out.contains("schema only"), "{out}");
    let ros = std::fs::read_to_string(d.path().join("out/ros/ros.txt")).unwrap_or_default();
    assert_eq!(
        ros,
        "ros lang=\"kotlin\" langs=[\"kotlin\"] module=\"\" files=1\n"
    );
    assert!(!d.path().join("out/capnp").exists());
    let (_, err, code) = go(d.path(), &["generate", "-t", "nosuch"]);
    assert_eq!(
        (err.as_str(), code),
        ("Error: no generate entry for target(s): nosuch\n", 1)
    );
}

#[test]
fn verify_is_up_to_date_after_generate_and_writes_nothing() {
    let d = project("", THING);
    let (_, err, _) = go(d.path(), &["verify"]);
    assert_eq!(
        err,
        "Error: @/buffers.lock does not exist yet — run `buffers generate` and commit it\n"
    );
    go(d.path(), &["generate"]);
    let before = std::fs::read(d.path().join("buffers.lock")).unwrap_or_default();
    let (out, err, code) = go(d.path(), &["verify"]);
    assert_eq!(
        (out.as_str(), err.as_str(), code),
        ("@/buffers.lock is up to date\n", "", 0)
    );
    assert_eq!(
        std::fs::read(d.path().join("buffers.lock")).unwrap_or_default(),
        before
    );
}

#[test]
fn verify_reports_what_a_change_to_the_protos_would_do() {
    let d = project("", THING);
    go(d.path(), &["generate"]);
    let more = THING.replace("string b = 2;", "string b = 2;\n  string c = 3;");
    write(d.path(), "proto/a/v1/thing.proto", &more);
    let (_, err, code) = go(d.path(), &["verify"]);
    assert_eq!(code, 1);
    assert!(
        err.starts_with("@/buffers.lock is out of date.\n\n"),
        "{err}"
    );
    assert!(
        err.contains("+ a.v1.Thing.c (proto field 3) takes ordinal 2"),
        "{err}"
    );
    assert!(err.ends_with("Run `buffers generate` and commit the result.\nError: the ordinal ledger would change\n"), "{err}");
}

#[test]
fn strict_makes_a_warning_an_error_after_the_files_are_written() {
    let d = project("strict: lint:error\n", THING);
    let (_, err, code) = go(d.path(), &["generate"]);
    assert_eq!(code, 1);
    assert!(err.contains("error: lint: x.Y: fake\n"), "{err}");
    assert!(
        err.ends_with("Error: 2 schema problem(s) — see above\n"),
        "{err}"
    );
    assert!(d.path().join("out/capnp/capnp.txt").exists());
}
