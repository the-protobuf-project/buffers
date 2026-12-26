//! The flatcc driver against a stand-in compiler: its arguments, its working
//! directory, a missing compiler with its hint, and a failure handed on.

use super::support::{TempDir, seed, strings, tree};
use crate::run::run_with;
use crate::{Group, Request, plan};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// Writes a stand-in flatcc that records its working directory and arguments, one
/// per line, in `record`, then exits with `code`.
fn fake(dir: &TempDir, record: &str, code: i32) -> PathBuf {
    let path = PathBuf::from(format!("{}/flatcc", dir.path()));
    let body = format!(
        "#!/bin/sh\n{{ pwd; for a in \"$@\"; do echo \"$a\"; done; }} > '{record}'\nexit {code}\n"
    );
    fs::write(&path, body).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// A request for C over two files of a seeded schema directory.
fn request(schema: &TempDir, out: &TempDir) -> Request {
    Request {
        target: "flatbuffers".into(),
        language: "c".into(),
        schema_dir: schema.path(),
        out_dir: format!("{}/gen", out.path()),
        files: strings(&["a.fbs", "b.fbs"]),
        ..Request::default()
    }
}

#[test]
fn flatcc_is_called_once_with_every_output_kind_from_the_schema_dir() {
    let schema = seed(&[("a.fbs", "table A {}\n"), ("b.fbs", "table B {}\n")]);
    let out = TempDir::new();
    let bin = TempDir::new();
    let record = format!("{}/record", bin.path());
    let tool = fake(&bin, &record, 0);
    run_with(&request(&schema, &out), &|name| {
        (name == "flatcc").then(|| tool.clone())
    })
    .unwrap();
    let text = fs::read_to_string(&record).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    // The copy is gone by now, so paths are compared as text; macOS spells a
    // temporary directory with and without a leading /private.
    let norm = |p: &str| p.strip_prefix("/private").unwrap_or(p).to_string();
    // flatcc runs in a copy of the schema directory, never in the user's own.
    assert_ne!(norm(lines[0]), norm(&schema.path()), "working directory");
    assert_eq!(
        norm(lines[0]),
        norm(lines[3]),
        "the copy is the include path"
    );
    assert!(
        !std::path::Path::new(lines[0]).exists(),
        "the copy is removed"
    );
    let gen_dir = format!("{}/gen", out.path());
    let want = ["-a", "-I", lines[3], "-o", gen_dir.as_str()];
    assert_eq!(&lines[1..6], &want, "{lines:?}");
    assert_eq!(&lines[6..], &["a.fbs", "b.fbs"], "one call, every file");
    assert!(tree(&out.path()).is_empty() && fs::metadata(&gen_dir).unwrap().is_dir());
}

#[test]
fn a_missing_flatcc_names_the_compiler_the_target_and_the_install_line() {
    let schema = seed(&[("a.fbs", "table A {}\n")]);
    let out = TempDir::new();
    let msg = run_with(&request(&schema, &out), &|_| None)
        .unwrap_err()
        .to_string();
    assert!(
        msg.starts_with(
            "flatcc is not on PATH, and the flatbuffers target needs it to produce c.\n    install: "
        ),
        "{msg}"
    );
    assert!(msg.contains("build it from source with CMake"), "{msg}");
}

#[test]
fn a_failing_flatcc_is_handed_on_with_its_command_line_and_exit_status() {
    let schema = seed(&[("a.fbs", "table A {}\n")]);
    let out = TempDir::new();
    let bin = TempDir::new();
    let tool = fake(&bin, &format!("{}/record", bin.path()), 255);
    let msg = run_with(&request(&schema, &out), &|_| Some(tool.clone()))
        .unwrap_err()
        .to_string();
    let want = format!(
        "flatcc -a -I {} -o {}/gen a.fbs b.fbs: exit status 255",
        schema.path(),
        out.path()
    );
    assert_eq!(msg, want);
}

#[test]
fn c_is_planned_one_call_per_directory_with_the_tree_mirrored_and_no_flatc_flags() {
    let group = |dir: &str, file: &str| Group {
        dir: dir.into(),
        files: vec![file.into()],
        ..Group::default()
    };
    let groups = [
        group("buffers", "buffers/w.fbs"),
        group("sensors/v1", "sensors/v1/s.fbs"),
    ];
    let reqs = plan("flatbuffers", "c", "/schema", "/out", &groups);
    let outs: Vec<&str> = reqs.iter().map(|r| r.out_dir.as_str()).collect();
    assert_eq!(outs, ["/out/buffers", "/out/sensors/v1"]);
    assert!(reqs.iter().all(|r| r.flags.is_empty() && r.language == "c"));
}
