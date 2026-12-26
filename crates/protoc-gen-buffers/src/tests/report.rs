//! After the target: the ledger, the diagnostics and the names of the files.

use super::Tmp;
use crate::output::{finish, report_diagnostics, strip_module};
use crate::params::Params;
use crate::seam::{OutFile, Rendered};
use buffers_core::diag::{Diagnostic, Rule};
use buffers_core::ledger::Lock;

fn diag(rule: Rule, node: &str, hint: &str) -> Diagnostic {
    Diagnostic {
        rule,
        node: node.into(),
        message: "m".into(),
        hint: hint.into(),
    }
}

fn file(name: &str) -> OutFile {
    OutFile {
        name: name.into(),
        content: "c".into(),
    }
}

fn params(lock: &str, strict: &str) -> Params {
    Params {
        target: "capnp".into(),
        lock: lock.into(),
        strict: strict.into(),
        languages: Vec::new(),
        go_module: String::new(),
    }
}

/// Reports with a spec, and returns the result and what went to stderr.
fn report(diags: Vec<Diagnostic>, spec: &str) -> (Result<(), String>, String) {
    let mut err = Vec::new();
    let r = report_diagnostics(diags, spec, &mut err);
    (r, String::from_utf8_lossy(&err).into_owned())
}

#[test]
fn warnings_are_printed_with_their_prefix_and_hint() {
    let (r, err) = report(
        vec![
            diag(Rule::Lint, "a.B", "do this"),
            diag(Rule::Target, "a.C", ""),
        ],
        "",
    );
    assert_eq!(r, Ok(()));
    assert_eq!(
        err,
        "protoc-gen-buffers: warning: lint: a.B: m\n    fix: do this\nprotoc-gen-buffers: warning: target: a.C: m\n"
    );
}

#[test]
fn errors_are_printed_after_the_warnings_and_counted() {
    let ds = vec![
        diag(Rule::Ordinal, "a.B", "x"),
        diag(Rule::Lint, "a.C", ""),
        diag(Rule::Ordinal, "a.D", ""),
    ];
    let (r, err) = report(ds, "ordinal:error");
    assert_eq!(r, Err("2 schema problem(s) — see above".into()));
    assert_eq!(
        err,
        "protoc-gen-buffers: warning: lint: a.C: m\nprotoc-gen-buffers: ordinal: a.B: m\n    fix: x\nprotoc-gen-buffers: ordinal: a.D: m\n"
    );
}

#[test]
fn true_makes_every_rule_an_error() {
    let (r, _) = report(vec![diag(Rule::Lint, "a.B", "")], "true");
    assert_eq!(r, Err("1 schema problem(s) — see above".into()));
}

#[test]
fn a_bad_spec_is_an_error() {
    let (r, err) = report(vec![diag(Rule::Lint, "a.B", "")], "nope");
    assert!(r.is_err_and(|e| e.starts_with("strict: ")));
    assert!(err.is_empty());
}

#[test]
fn the_ledger_is_written_even_when_the_diagnostics_fail_the_run() {
    let t = Tmp::new();
    let p = t.at("buffers.lock");
    let r = Rendered {
        files: vec![file("a.capnp")],
        lock: Some(Lock::new()),
        diags: vec![diag(Rule::Lint, "a.B", "")],
    };
    let mut err = Vec::new();
    let got = finish(r, &params(&p, "true"), "", &mut err);
    assert_eq!(got, Err("1 schema problem(s) — see above".into()));
    assert!(std::path::Path::new(&p).exists());
}

#[test]
fn the_ledger_is_written_before_the_warnings_are_printed() {
    let t = Tmp::new();
    let p = t.at("sub/buffers.lock");
    let r = Rendered {
        files: Vec::new(),
        lock: Some(Lock::new()),
        diags: vec![diag(Rule::Lint, "a.B", "")],
    };
    let mut err = Vec::new();
    assert_eq!(finish(r, &params(&p, ""), "", &mut err), Ok(Vec::new()));
    assert!(std::path::Path::new(&p).exists());
    assert!(!err.is_empty());
}

#[test]
fn a_ledger_that_cannot_be_written_fails_before_any_warning() {
    let t = Tmp::new();
    let p = t.at("");
    let r = Rendered {
        files: Vec::new(),
        lock: Some(Lock::new()),
        diags: vec![diag(Rule::Lint, "a.B", "")],
    };
    let mut err = Vec::new();
    let got = finish(r, &params(p.trim_end_matches('/'), ""), "", &mut err);
    assert!(got.is_err_and(|e| e.starts_with("write ")));
    assert!(err.is_empty());
}

#[test]
fn an_empty_module_keeps_the_names() {
    assert_eq!(
        strip_module(vec![file("a/b.capnp")], ""),
        Ok(vec![file("a/b.capnp")])
    );
}

#[test]
fn a_module_prefix_is_taken_off() {
    let got = strip_module(vec![file("x/a/b.capnp"), file("x/c.capnp")], "x");
    assert_eq!(got, Ok(vec![file("a/b.capnp"), file("c.capnp")]));
}

#[test]
fn the_first_file_without_the_prefix_is_named() {
    let got = strip_module(
        vec![
            file("x/a.capnp"),
            file("probe/tiny/v1/tiny.capnp"),
            file("y.capnp"),
        ],
        "x",
    );
    assert_eq!(
        got,
        Err("probe/tiny/v1/tiny.capnp: generated file does not match prefix \"x\"".into())
    );
    // The prefix is a directory: "xa/b" does not have it.
    assert!(strip_module(vec![file("xa/b.capnp")], "x").is_err());
}
