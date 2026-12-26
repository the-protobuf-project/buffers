//! Port of the Go `collide_test.go` of the Thrift target: the flat scope of a
//! file, and a doc comment that cannot be closed by its content.

use buffers_core::provenance::Info;
use buffers_core::targets::thrift::docs::close_safe;
use buffers_core::targets::{Request, Target};

#[path = "model/mod.rs"]
mod model;

/// The diagnostic messages the Thrift target adds for one file of protos.
fn diagnostics(proto: &str) -> Vec<String> {
    let src = format!("syntax = \"proto3\";\npackage p;\n{proto}");
    let schema = model::inline::schema_of(&[("p/p.proto", src.as_str())]);
    let info = Info::default();
    let req = Request {
        schema: &schema,
        info: &info,
        languages: &[],
        go_module: "",
        lang: "",
    };
    let answer = Target::Thrift
        .render(&req)
        .unwrap_or_else(|e| panic!("{e}"));
    answer.diags.iter().map(|d| d.message.clone()).collect()
}

#[test]
fn flattened_names_collide() {
    let msgs = diagnostics("message FooBar {}\nmessage Foo { message Bar {} }\n");
    assert_eq!(msgs.len(), 1, "{msgs:?}");
    for want in ["p.FooBar", "p.Foo.Bar", "FooBar"] {
        assert!(msgs[0].contains(want), "{want} not in {}", msgs[0]);
    }
}

#[test]
fn distinct_names_do_not_collide() {
    let msgs = diagnostics("message Foo { message Bar {} }\nenum Kind { KIND_UNSPECIFIED = 0; }\n");
    assert!(msgs.is_empty(), "{msgs:?}");
}

#[test]
fn a_doc_comment_cannot_be_closed_by_its_content() {
    assert!(!close_safe("ends a block comment with */ inside").contains("*/"));
    assert_eq!(
        close_safe("nothing to defuse here"),
        "nothing to defuse here"
    );
}
