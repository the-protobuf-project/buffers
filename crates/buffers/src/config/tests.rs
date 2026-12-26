//! Unit tests of the Go path helpers.

use super::gopath::{clean, dir, join};
use std::path::Path;

#[test]
fn clean_matches_go() {
    for (given, want) in [
        ("", "."),
        (".", "."),
        ("a/b/../c", "a/c"),
        ("a//b/./c/", "a/b/c"),
        ("../a", "../a"),
        ("a/../..", ".."),
        ("/..", "/"),
        ("/a/../b", "/b"),
    ] {
        assert_eq!(clean(given), want, "clean({given:?})");
    }
}

#[test]
fn join_drops_empty_elements() {
    assert_eq!(join(&["", ""]), "");
    assert_eq!(join(&["sub", ""]), "sub");
    assert_eq!(join(&["", "x"]), "x");
    assert_eq!(join(&["sub", "/abs"]), "sub/abs");
    assert_eq!(join(&["gen", "_lang/capnp", "go"]), "gen/_lang/capnp/go");
}

#[test]
fn dir_matches_go() {
    assert_eq!(dir(Path::new("buffers.yaml")), ".");
    assert_eq!(dir(Path::new("sub/buffers.yaml")), "sub");
    assert_eq!(dir(Path::new("/buffers.yaml")), "/");
    assert_eq!(dir(Path::new("./a/b.yaml")), "a");
}
