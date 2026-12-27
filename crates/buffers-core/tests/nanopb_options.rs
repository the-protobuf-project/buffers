//! The nanopb target: the option lines of fields the recorded case of
//! `kiln plugin test` (testdata/bounds-nanopb) does not have, and the warnings,
//! which that case does not compare.

mod model;

use buffers_core::graph::{Options, Schema};
use buffers_core::provenance::Info;
use buffers_core::targets::{Answer, Request, Target};
use model::inline::{build_of, schema_of};

/// Renders a graph for nanopb.
fn answer(schema: &Schema, lang: &str) -> Result<Answer, String> {
    Target::Nanopb.render(&Request {
        schema,
        info: &Info::default(),
        languages: &[],
        go_module: "",
        lang,
    })
}

/// The proto of a package `p.v1` with this body.
fn proto(syntax: &str, body: &str) -> String {
    let import = "import \"buffers/v1/annotations.proto\";\n";
    format!(
        "syntax = \"{syntax}\";\npackage p.v1;\noption go_package = \"x.test/p;p\";\n{import}{body}"
    )
}

/// The option lines and the comments of a file, below the header, and the
/// warnings as `NODE: MESSAGE`.
fn lines_of(schema: &Schema, path: &str) -> (Vec<String>, Vec<String>) {
    let got = answer(schema, "").unwrap_or_else(|e| panic!("{e}"));
    let file = got.files.iter().find(|f| f.path == path);
    let text = file.map_or_else(|| panic!("no {path}"), |f| f.content.as_str());
    let lines = text
        .lines()
        .skip_while(|l| l.starts_with('#') || l.is_empty());
    let diags = got
        .diags
        .iter()
        .map(|d| format!("{}: {}", d.node, d.message));
    (lines.map(str::to_string).collect(), diags.collect())
}

/// The same for one proto of these messages. The first line is the exclusion of
/// `buffers/v1/annotations.proto` and is checked here.
fn of(syntax: &str, body: &str) -> (Vec<String>, Vec<String>) {
    let text = proto(syntax, body);
    let (mut lines, diags) = lines_of(&schema_of(&[("p/v1/p.proto", &text)]), "p/v1/p.options");
    let first = lines.remove(0);
    assert_eq!(
        first,
        "p/v1/p.proto exclude:\"buffers/v1/annotations.proto\""
    );
    lines.retain(|l| !l.is_empty());
    (lines, diags)
}

#[test]
fn a_fixed_length_wins_over_a_maximum() {
    let (lines, diags) = of(
        "proto3",
        "message M {
           bytes a = 1 [(buffers.v1.field) = {max_len: 9 fixed_len: 4}];
           repeated int32 b = 2 [(buffers.v1.field) = {max_len: 9 fixed_len: 4}];
         }",
    );
    assert_eq!(
        lines,
        [
            "p.v1.M.a max_size:4 fixed_length:true",
            "p.v1.M.b max_count:4 fixed_count:true"
        ]
    );
    assert!(diags.is_empty(), "{diags:?}");
}

#[test]
fn a_group_is_left_out_with_a_warning() {
    let (lines, diags) = of(
        "proto2",
        "message M { optional group Old = 1 { optional int32 a = 1; } }",
    );
    assert_eq!(
        lines,
        [
            "# p.v1.M.old: nanopb has no groups, so it is left out",
            "p.v1.M.old type:FT_IGNORE"
        ]
    );
    assert_eq!(
        diags,
        ["p.v1.M.old: nanopb has no proto2 groups, so the field is left out of the C struct"]
    );
}

#[test]
fn a_cycle_of_two_messages_is_cut_once() {
    let (lines, diags) = of(
        "proto3",
        "message A { int32 n = 1; B b = 2; } message B { int32 n = 1; A a = 2; }",
    );
    assert_eq!(
        lines.last().map(String::as_str),
        Some("p.v1.B.a type:FT_CALLBACK")
    );
    assert_eq!((lines.len(), diags.len()), (2, 1), "{lines:?} {diags:?}");
}

#[test]
fn a_list_without_a_bound_does_not_hold_its_message() {
    let (lines, diags) = of("proto3", "message A { int32 n = 1; repeated A kids = 2; }");
    assert_eq!(lines, ["# p.v1.A.kids: no max_len, so a callback"]);
    assert!(diags[0].starts_with("p.v1.A.kids: this repeated field has no bound"));
}

#[test]
fn a_callback_deep_inside_a_oneof_arm_is_told_and_a_bounded_arm_is_not() {
    let (_, diags) = of(
        "proto3",
        "message M { oneof o { A a = 1; C c = 2; } } message A { B b = 1; }
         message B { string s = 1; } message C { string s = 1 [(buffers.v1.field).max_len = 3]; }",
    );
    assert_eq!(diags.len(), 2, "{diags:?}");
    assert!(diags[0].starts_with("p.v1.M.a: p.v1.B.s is a callback inside this oneof arm"));
    assert!(diags[1].starts_with("p.v1.B.s: this string field has no bound"));
}

#[test]
fn a_type_nested_in_a_left_out_message_takes_its_fields_with_it() {
    let (lines, _) = of(
        "proto3",
        "message M { Gone.Kind kind = 1; }
         message Gone { option (buffers.v1.message).targets = \"capnp\"; enum Kind { KIND_UNSPECIFIED = 0; } }",
    );
    assert_eq!(
        lines[1..],
        ["p.v1.M.kind type:FT_IGNORE", "p.v1.Gone skip_message:true"]
    );
}

/// A dependency reached through a public import keeps its header; one that only an
/// unused type needs does not, and a message that nothing uses is not warned about.
#[test]
fn imports_are_kept_when_a_type_comes_through_them() {
    let body = "message M { Used u = 1; }";
    let import = "import \"p/v1/via.proto\";\nimport \"p/v1/idle.proto\";\n";
    let main = proto("proto3", &format!("{import}{body}"));
    let plain = |b: &str| {
        format!("syntax = \"proto3\";\npackage p.v1;\noption go_package = \"x.test/p;p\";\n{b}")
    };
    let via = plain("import public \"p/v1/used.proto\";");
    let used = plain("message Used { int32 a = 1; } message Spare { string s = 1; }");
    let idle = plain("message Idle { string s = 1; }");
    let schema = build_of(
        &[("p/v1/p.proto", &main)],
        &[
            ("p/v1/via.proto", &via),
            ("p/v1/used.proto", &used),
            ("p/v1/idle.proto", &idle),
        ],
        &Options::default(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let (lines, diags) = lines_of(&schema, "p/v1/p.options");
    assert_eq!(
        lines,
        ["p/v1/p.proto exclude:\"buffers/v1/annotations.proto\" exclude:\"p/v1/idle.proto\""]
    );
    assert!(diags.is_empty(), "{diags:?}");
    let files = answer(&schema, "c").unwrap_or_else(|e| panic!("{e}")).files;
    let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(
        paths,
        ["p/v1/p.options", "p/v1/used.options", "p/v1/via.options"]
    );
}

#[test]
fn only_c_is_a_language_and_the_header_names_no_ledger() {
    let schema = schema_of(&[(
        "p/v1/p.proto",
        &proto("proto3", "message M { int32 a = 1; }"),
    )]);
    let err = answer(&schema, "go").err().unwrap_or_default();
    assert_eq!(err, "nanopb cannot emit \"go\"; supported: c");
    let got = answer(&schema, "schema").unwrap_or_else(|e| panic!("{e}"));
    assert!(
        !got.files[0].content.contains("ledger"),
        "{}",
        got.files[0].content
    );
}
