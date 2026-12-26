//! The language check of the FlatBuffers target: flatc's languages, `c` (made by
//! flatcc from the same schema) and the refusal of the rest.

use buffers_core::provenance::Info;
use buffers_core::targets::{Request, Target};

#[path = "model/mod.rs"]
mod model;

const PROTO: &str = "syntax = \"proto3\";\npackage p.v1;\n\
enum Kind { KIND_UNSPECIFIED = 0; KIND_A = 1; }\n\
message M { string name = 1; Kind kind = 2; map<string, int32> tags = 3; \
oneof pick { int32 a = 4; string b = 5; } }\n";

/// Renders the protos for one language, as the target is asked.
fn ask(protos: &[(&str, &str)], lang: &str) -> Result<Vec<(String, String)>, String> {
    let schema = model::inline::schema_of(protos);
    let info = Info::default();
    let req = Request {
        schema: &schema,
        info: &info,
        languages: &[],
        go_module: "",
        lang,
    };
    let answer = Target::Flatbuffers.render(&req)?;
    Ok(answer
        .files
        .into_iter()
        .map(|f| (f.path, f.content))
        .collect())
}

#[test]
fn c_is_accepted_and_emits_the_same_bytes_as_no_language() {
    let protos = [("p/v1/p.proto", PROTO)];
    let none = ask(&protos, "").expect("no language");
    assert!(!none.is_empty());
    assert_eq!(ask(&protos, "c").expect("c"), none);
    assert_eq!(ask(&protos, "cpp").expect("cpp"), none);
}

#[test]
fn an_unknown_language_gets_the_old_sentence_without_c_in_the_list() {
    let protos = [("p/v1/p.proto", PROTO)];
    let want = "flatbuffers cannot emit \"cobol\"; flatc supports: cpp, csharp, dart, go, java, \
kotlin, kotlin-kmp, lobster, lua, nim, php, python, rust, swift, ts";
    assert_eq!(ask(&protos, "cobol"), Err(want.to_string()));
    assert!(ask(&protos, "C").is_err(), "the name is case sensitive");
}
