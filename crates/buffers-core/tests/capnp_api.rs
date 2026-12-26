//! The public edges of the Cap'n Proto target: the languages it offers, the
//! annotation helpers the command line asks, and the error for a language it
//! cannot emit.

#![allow(unused_imports)] // the kit re-exports more than one test uses
include!("targetkit/root.rs");

use buffers_core::graph::Options;
use buffers_core::provenance::Info;
use buffers_core::targets::capnp::{LANGUAGES, annotation_languages, needs_annotations};
use buffers_core::targets::{Request, Target};
use model::cases::build_case;

#[test]
fn the_languages_are_the_go_list() {
    assert_eq!(
        LANGUAGES,
        [
            "schema", "c++", "cpp", "go", "rust", "java", "kotlin", "python", "ts", "csharp"
        ]
    );
}

#[test]
fn only_go_and_java_need_annotation_blocks() {
    assert_eq!(annotation_languages(), ["go", "java"]);
    for lang in ["go", "golang", "Go", "java", "kotlin", "kt", "Java"] {
        assert!(needs_annotations(lang), "{lang}");
    }
    for lang in [
        "",
        "c++",
        "cpp",
        "rust",
        "ts",
        "typescript",
        "python",
        "schema",
        "csharp",
    ] {
        assert!(!needs_annotations(lang), "{lang}");
    }
}

#[test]
fn a_language_it_cannot_emit_is_the_error() {
    let schema = build_case("proto3", &Options::default()).unwrap_or_else(|e| panic!("{e}"));
    let info = Info::default();
    let req = |lang| Request {
        schema: &schema,
        info: &info,
        languages: &[],
        go_module: "",
        lang,
    };
    let want = "capnp cannot emit \"swift\"; supported: c++, cpp, go, rust, java, kotlin, python, ts, csharp";
    assert_eq!(Target::Capnp.render(&req("swift")), Err(want.to_string()));
    for ok in ["", "schema", "go", "kotlin"] {
        assert!(Target::Capnp.render(&req(ok)).is_ok(), "{ok}");
    }
}
