//! `buffers generate` around a fake pipeline: the dry-run lines, the ledger,
//! the diagnostics report, the strict spec and the compile messages.

use buffers::cli::run;
use buffers::config::Config;
use buffers::pipeline::{FileMeta, Pipeline, RenderRequest, Sink};
use buffers_core::diag::{Diagnostic, Rule};
use buffers_core::ledger::Lock;
use std::cell::RefCell;
use std::path::Path;

// A pipeline that renders one fixed file per entry and records its requests.
#[derive(Default)]
struct Fake {
    diags: Vec<Diagnostic>,
    lock: Option<Lock>,
    // What each render was asked: target, languages, language, go module.
    calls: RefCell<Vec<String>>,
}

impl Pipeline for Fake {
    type Model = ();
    fn build(&self, _cfg: &Config) -> Result<(), String> {
        Ok(())
    }
    fn render(
        &self,
        _c: &Config,
        _m: &(),
        req: &RenderRequest<'_>,
        sink: &mut dyn Sink,
    ) -> Result<(), String> {
        self.calls.borrow_mut().push(format!(
            "{} {:?} {:?} {:?}",
            req.entry.target, req.languages, req.language, req.go_module
        ));
        sink.put("p/v1/x.capnp", b"schema")
    }
    fn lock(&self, _m: &()) -> Option<Lock> {
        self.lock.clone()
    }
    fn diagnostics(&self, _m: &()) -> Vec<Diagnostic> {
        self.diags.clone()
    }
    fn files(&self, _m: &()) -> Vec<FileMeta> {
        Vec::new()
    }
}

fn diag() -> Diagnostic {
    Diagnostic {
        rule: Rule::Ordinal,
        node: "a.B".into(),
        message: "gap".into(),
        hint: "reserve it".into(),
    }
}

/// Runs buffers with the fake: stdout and stderr with the directory made `@`, and the code.
fn go(fake: &Fake, dir: &Path, body: &str, args: &[&str]) -> (String, String, i32) {
    let config = dir.join("buffers.yaml");
    if let Err(e) = std::fs::write(&config, body) {
        panic!("write config: {e}");
    }
    let mut argv: Vec<String> = vec![
        "generate".into(),
        "-c".into(),
        config.to_string_lossy().into(),
    ];
    argv.extend(args.iter().map(|a| (*a).to_string()));
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&argv, fake, &mut out, &mut err);
    let at =
        |b: Vec<u8>| String::from_utf8_lossy(&b).replace(&dir.to_string_lossy().to_string(), "@");
    (at(out), at(err), code)
}

const BODY: &str = "version: v1\nproto:\n  paths: [proto]\nout: out\nlock: buffers.lock\ngenerate:\n  - target: capnp\n    languages: [go, rust]\n  - target: ros\n";

#[test]
fn a_dry_run_reports_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let fake = Fake {
        lock: Some(Lock::new()),
        ..Fake::default()
    };
    let (out, err, code) = go(&fake, dir.path(), BODY, &["--dry-run"]);
    assert_eq!((err.as_str(), code), ("", 0));
    let want = format!(
        "  would write @/out/capnp/p/v1/x.capnp (6 bytes)\n{:<12} -> @/out/capnp (1 files)\n  would write @/out/ros/p/v1/x.capnp (6 bytes)\n{:<12} -> @/out/ros (1 files)\n",
        "capnp", "ros"
    );
    assert!(out.starts_with(&want), "{out}");
    assert!(out.contains("  would write @/buffers.lock ("), "{out}");
    assert!(
        out.ends_with("\ndry run: 2 files would be written\n"),
        "{out}"
    );
    assert!(!dir.path().join("out").exists());
    assert!(!dir.path().join("buffers.lock").exists());
}

#[test]
fn a_real_run_writes_files_and_the_ledger() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let fake = Fake {
        lock: Some(Lock::new()),
        ..Fake::default()
    };
    let body = BODY.replace("    languages: [go, rust]\n", "");
    let (out, err, code) = go(&fake, dir.path(), &body, &[]);
    assert_eq!((err.as_str(), code), ("", 0));
    assert_eq!(
        out,
        "capnp        -> @/out/capnp (1 files)\nros          -> @/out/ros (1 files)\n"
    );
    assert_eq!(
        std::fs::read(dir.path().join("out/ros/p/v1/x.capnp")).unwrap_or_default(),
        b"schema"
    );
    assert!(
        std::fs::read_to_string(dir.path().join("buffers.lock"))
            .is_ok_and(|s| s.contains("version: 1"))
    );
}

#[test]
fn renders_are_asked_for_the_languages_of_the_entry_or_the_override() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let fake = Fake::default();
    go(&fake, dir.path(), BODY, &["--dry-run", "--target", "capnp"]);
    go(&fake, dir.path(), BODY, &["--dry-run", "--lang", "kotlin"]);
    let calls = fake.calls.borrow().clone();
    assert_eq!(calls[0], "capnp [\"go\", \"rust\"] \"go\" \"\"");
    assert_eq!(calls[1], "capnp [\"kotlin\"] \"kotlin\" \"\"");
    assert_eq!(calls[2], "ros [\"kotlin\"] \"kotlin\" \"\"");
    assert_eq!(calls.len(), 3);
}

#[test]
fn warnings_print_and_strict_errors_fail() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let fake = Fake {
        diags: vec![diag()],
        ..Fake::default()
    };
    let (_, err, code) = go(&fake, dir.path(), BODY, &["--dry-run"]);
    assert_eq!(
        (err.as_str(), code),
        ("warning: ordinal: a.B: gap\n    fix: reserve it\n", 0)
    );
    let strict = BODY.replace("lock: buffers.lock\n", "strict: ordinal:error\n");
    let (_, err, code) = go(&fake, dir.path(), &strict, &["--dry-run"]);
    let want =
        "error: ordinal: a.B: gap\n    fix: reserve it\nError: 1 schema problem(s) — see above\n";
    assert_eq!((err.as_str(), code), (want, 1));
    let bad = BODY.replace("lock: buffers.lock\n", "strict: bogus:error\n");
    let (_, err, _) = go(&fake, dir.path(), &bad, &["--dry-run"]);
    assert_eq!(
        err,
        "Error: strict: unknown rule \"bogus\" (valid rules: layout, lint, ordinal, target)\n"
    );
}

#[test]
fn an_entry_of_an_unknown_target_names_the_valid_ones() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let body = BODY.replace("target: ros", "target: nosuch");
    let (out, err, code) = go(&Fake::default(), dir.path(), &body, &["--dry-run"]);
    assert!(out.ends_with("capnp        -> @/out/capnp (1 files)\n"));
    assert_eq!(
        err,
        "Error: unknown target \"nosuch\" — valid targets: capnp, erpc, flatbuffers, nanopb, ros, thrift, wire\n"
    );
    assert_eq!(code, 1);
}

#[test]
fn compile_says_what_it_skips() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let body = "version: v1\nproto:\n  paths: [proto]\nout: out\ngenerate:\n  - target: ros\n    languages: [cpp]\n  - target: capnp\n    languages: [python]\n";
    let (out, err, code) = go(&Fake::default(), dir.path(), body, &[]);
    assert_eq!((err.as_str(), code), ("", 0));
    let skip = format!(
        "{:<12}   schema only — ros code is generated by the consuming build, not by a standalone compiler\n",
        "ros"
    );
    assert!(out.contains(&skip), "{out}");
    assert!(
        out.contains(&format!(
            "{:<12}   pycapnp loads the .capnp at run time",
            "capnp"
        )),
        "{out}"
    );
    assert!(out.ends_with("(python)\n"), "{out}");
}
