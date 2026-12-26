//! The helpers of the Go import path rules: Go's `path.Base` and
//! protobuf-go's name sanitising.

use buffers_core::gopkg::names::{base, go_sanitized};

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
