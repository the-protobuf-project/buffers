//! The shared Go path rules: the inputs the four former copies were tested on.

use buffers_core::gopath::{clean, dir, join};

#[test]
fn clean_follows_go() {
    for (given, want) in [
        ("", "."),
        (".", "."),
        ("/", "/"),
        ("//", "/"),
        ("a//b/", "a/b"),
        ("a/./b/../c", "a/c"),
        ("../x", "../x"),
        ("a/../..", ".."),
        ("/..", "/"),
        ("/../a", "/a"),
        ("../../a", "../../a"),
    ] {
        assert_eq!(clean(given), want, "clean({given:?})");
    }
}

#[test]
fn join_drops_empty_elements() {
    assert_eq!(join(&["", ""]), "");
    assert_eq!(join(&[]), "");
    assert_eq!(join(&["sub", ""]), "sub");
    assert_eq!(join(&["", "x"]), "x");
    assert_eq!(join(&["sub", "/abs"]), "sub/abs");
    assert_eq!(join(&["a", "../.."]), "..");
    assert_eq!(join(&["gen", "_lang/capnp", "go"]), "gen/_lang/capnp/go");
}

#[test]
fn dir_follows_go() {
    for (p, want) in [
        ("top.proto", "."),
        ("v1/all.proto", "v1"),
        ("probe/b/v1/b.proto", "probe/b/v1"),
        ("/a.proto", "/"),
        ("a//b/c.proto", "a/b"),
        ("a/./b/../c/d.proto", "a/c"),
        ("../x.proto", ".."),
        ("a/b/", "a/b"),
        ("", "."),
    ] {
        assert_eq!(dir(p), want, "{p}");
    }
}
