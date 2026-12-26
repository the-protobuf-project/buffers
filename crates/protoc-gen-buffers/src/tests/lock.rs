//! The ledger file: read before the target runs, written after it. The texts
//! are those of the baseline case `lockerr`.

use super::{Tmp, bare, error, reaches_target, run};
use crate::lockfile::write_lock;
use buffers_core::ledger::{LOCK_HEADER, Lock};

/// The error of a run with this ledger path and no file to generate.
fn err_of(lock: &str, more: &str) -> String {
    error(&run(&bare(&format!("target=capnp,lock={lock}{more}"))))
}

#[test]
fn a_malformed_ledger_is_an_error_of_generation() {
    let t = Tmp::new();
    let p = t.at("buffers.lock");
    std::fs::write(&p, "::: not yaml\n\t[\n").unwrap_or_default();
    // Go says "yaml: line 2: found a tab character ..."; the reader of buffers-core
    // words it its own way (difference L2), and both refuse the file.
    let got = err_of(&p, "");
    assert!(got.starts_with(&format!("parse {p}: yaml: ")), "{got}");
}

#[test]
fn a_ledger_of_another_version_is_refused() {
    let t = Tmp::new();
    let p = t.at("buffers.lock");
    std::fs::write(&p, "version: 2\n").unwrap_or_default();
    assert_eq!(
        err_of(&p, ""),
        format!("parse {p}: ledger version 2 is not supported by this build (expected 1)")
    );
}

#[test]
fn a_missing_ledger_is_an_empty_one() {
    let t = Tmp::new();
    assert!(reaches_target(&bare(&format!(
        "target=capnp,lock={}",
        t.at("none.lock")
    ))));
}

#[test]
fn an_empty_path_turns_the_ledger_off() {
    // The file is not even read, so a bad one does no harm.
    assert!(reaches_target(&bare("target=capnp,lock=")));
}

#[test]
fn a_directory_is_no_ledger() {
    let t = Tmp::new();
    let p = t.at("");
    let p = p.trim_end_matches('/');
    assert_eq!(err_of(p, ""), format!("read {p}: read {p}: is a directory"));
}

#[test]
fn the_severity_spec_is_read_before_the_ledger() {
    let t = Tmp::new();
    let p = t.at("buffers.lock");
    std::fs::write(&p, "::: not yaml\n\t[\n").unwrap_or_default();
    assert!(err_of(&p, ",strict=bogus:error").starts_with("strict: unknown rule"));
}

#[test]
fn the_target_is_checked_before_the_ledger() {
    let t = Tmp::new();
    let p = t.at("buffers.lock");
    std::fs::write(&p, "version: 2\n").unwrap_or_default();
    let out = error(&run(&bare(&format!("target=nosuch,lock={p}"))));
    assert!(out.starts_with("unknown target \"nosuch\""));
}

#[test]
fn the_ledger_is_written_with_its_directory() {
    let t = Tmp::new();
    let p = t.at("out/ledger/x.lock");
    assert_eq!(write_lock(Some(&Lock::new()), &p), Ok(()));
    let text = std::fs::read_to_string(&p).unwrap_or_default();
    assert!(
        text.starts_with(LOCK_HEADER) && text.ends_with("version: 1\n"),
        "{text}"
    );
}

#[test]
fn the_ledger_replaces_the_file_it_finds() {
    let t = Tmp::new();
    let p = t.at("buffers.lock");
    std::fs::write(
        &p,
        "old and longer than the new one, for sure, yes, very much so\n".repeat(200),
    )
    .unwrap_or_default();
    assert_eq!(write_lock(Some(&Lock::new()), &p), Ok(()));
    assert_eq!(
        std::fs::read_to_string(&p).unwrap_or_default(),
        Lock::new().marshal()
    );
}

#[test]
fn no_path_or_no_ledger_writes_nothing() {
    let t = Tmp::new();
    let p = t.at("buffers.lock");
    assert_eq!(write_lock(Some(&Lock::new()), ""), Ok(()));
    assert_eq!(write_lock(None, &p), Ok(()));
    assert!(!std::path::Path::new(&p).exists());
}

#[test]
fn a_directory_that_cannot_be_made_is_named() {
    let t = Tmp::new();
    let file = t.at("f");
    std::fs::write(&file, "x").unwrap_or_default();
    let got = write_lock(Some(&Lock::new()), &format!("{file}/sub/x.lock"));
    assert_eq!(
        got,
        Err(format!("create {file}/sub: mkdir {file}: not a directory"))
    );
}

#[test]
fn a_file_that_cannot_be_opened_is_named() {
    let t = Tmp::new();
    let p = t.at("");
    let p = p.trim_end_matches('/');
    assert_eq!(
        write_lock(Some(&Lock::new()), p),
        Err(format!("write {p}: open {p}: is a directory"))
    );
}
