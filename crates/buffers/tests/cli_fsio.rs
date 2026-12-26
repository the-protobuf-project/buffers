//! Directories and files as Go's `os` package makes them, and what a failing
//! write leaves behind: the files put before it stay.

use buffers::cmd::fsio::{mkdir_all, write_file};
use buffers::cmd::output::DiskSink;
use buffers::pipeline::Sink;
use std::path::Path;

/// A fresh directory.
fn dir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"))
}

/// The path below `d`, as text.
fn at(d: &Path, rel: &str) -> String {
    d.join(rel).to_string_lossy().into_owned()
}

#[test]
fn mkdir_all_makes_parents_and_accepts_what_exists() {
    let d = dir();
    let deep = at(d.path(), "a/b/c");
    assert_eq!(mkdir_all(&deep), Ok(()));
    assert_eq!(mkdir_all(&deep), Ok(()));
    assert!(d.path().join("a/b/c").is_dir());
}

#[test]
fn mkdir_all_names_the_file_that_is_in_the_way() {
    let d = dir();
    let file = at(d.path(), "f");
    assert_eq!(write_file(&file, b"x"), Ok(()));
    assert_eq!(
        mkdir_all(&file),
        Err(format!("mkdir {file}: not a directory"))
    );
    let below = at(d.path(), "f/a/b");
    assert_eq!(
        mkdir_all(&below),
        Err(format!("mkdir {file}: not a directory"))
    );
}

#[test]
fn write_file_replaces_and_names_a_directory() {
    let d = dir();
    let file = at(d.path(), "w");
    assert_eq!(write_file(&file, b"long text"), Ok(()));
    assert_eq!(write_file(&file, b"x"), Ok(()));
    assert_eq!(std::fs::read(&file).ok(), Some(b"x".to_vec()));
    let here = at(d.path(), "");
    let err = write_file(&here, b"x").err().unwrap_or_default();
    assert!(err.ends_with(": is a directory"), "{err}");
}

#[test]
fn a_failing_put_leaves_the_files_before_it() {
    let d = dir();
    let out = at(d.path(), "out");
    assert_eq!(write_file(&at(d.path(), "blocked"), b"x"), Ok(()));
    let mut sink_out = Vec::new();
    let mut sink = DiskSink::new(&out, false, &mut sink_out);
    assert_eq!(sink.put("a/one.txt", b"1"), Ok(()));
    assert_eq!(sink.put("a/two.txt", b"2"), Ok(()));
    let blocked = at(d.path(), "blocked");
    let mut other = DiskSink::new(&blocked, false, &mut sink_out);
    let err = other.put("x/three.txt", b"3").err().unwrap_or_default();
    assert_eq!(
        err,
        format!("create {blocked}/x: mkdir {blocked}: not a directory")
    );
    assert!(d.path().join("out/a/one.txt").is_file());
    assert!(d.path().join("out/a/two.txt").is_file());
}
