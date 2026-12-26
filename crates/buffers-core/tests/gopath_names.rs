//! Go's path helpers and protobuf-go's name rules, as the plugin shell uses them.

use buffers_core::gopath::dir;
use buffers_core::gopkg::names::{base, go_sanitized};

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
        ("", "."),
    ] {
        assert_eq!(dir(p), want, "{p}");
    }
}

#[test]
fn base_follows_go() {
    for (p, want) in [
        ("a/b.proto", "b.proto"),
        ("b.proto", "b.proto"),
        ("a/b/", "b"),
        ("", "."),
        ("///", "/"),
        ("a/", "a"),
    ] {
        assert_eq!(base(p), want, "{p}");
    }
}

#[test]
fn sanitizing_follows_protobuf_go() {
    for (p, want) in [
        ("v1", "v1"),
        ("my-pkg", "my_pkg"),
        ("1x", "_1x"),
        ("go", "_go"),
        ("type", "_type"),
        ("", "_"),
        ("a.b", "a_b"),
        ("Müller", "Müller"),
    ] {
        assert_eq!(go_sanitized(p), want, "{p}");
    }
}
