//! A proto3 field of a closed enum, which Go's descriptor check refused and
//! kiln 0.4.4 accepts (kiln issue #121). The texts and the order were measured
//! on the old binary. They need kiln: set KILN, or put it on PATH.

use super::{Tmp, assert_fatal, reaches_target, run};
use kiln_abi::plugintest::request_with;
use std::path::{Path, PathBuf};

/// The proto2 file with the closed enum.
const CLOSED: &str = "syntax = \"proto2\";\npackage probe.oe.v1;\noption go_package = \"example.com/oe;oe\";\nenum Closed { CLOSED_A = 1; CLOSED_B = 2; }\n";

/// A proto3 file that imports the closed enum, with this body.
fn proto3(body: &str) -> String {
    format!(
        "syntax = \"proto3\";\npackage probe.oe.v1;\noption go_package = \"example.com/oe;oe\";\nimport \"probe/oe/v1/oe.proto\";\n{body}\n"
    )
}

/// The text Go gave for the field.
fn refusal(file: &str, field: &str) -> String {
    format!(
        "invalid FileDescriptorProto \"probe/oe/v1/{file}\": proto:\u{a0}message field \"probe.oe.v1.{field}\" using proto3 semantics may only depend on open enums"
    )
}

/// Writes the files below `dir` and returns the path.
fn tree(dir: &Tmp, name: &str, files: &[(&str, String)]) -> PathBuf {
    let root = PathBuf::from(dir.at(name));
    for (file, text) in files {
        let at = root.join("probe/oe/v1").join(file);
        std::fs::create_dir_all(at.parent().unwrap_or(&root)).unwrap_or_default();
        std::fs::write(&at, text).unwrap_or_default();
    }
    root
}

/// The request for the protos of `files`, every one to generate, plus the
/// proto2 file of the closed enum.
fn request(files: &[(&str, String)], param: &str) -> Vec<u8> {
    let tmp = Tmp::new();
    let mut all = files.to_vec();
    all.push(("oe.proto", CLOSED.to_string()));
    let root = tree(&tmp, "p", &all);
    request_with(root, param, None::<&Path>)
}

/// The run of the plugin on these files.
fn refused(files: &[(&str, String)]) -> super::Outcome {
    run(&request(files, "target=wire,lock="))
}

#[test]
fn an_optional_field_of_a_closed_enum_is_refused() {
    let out = refused(&[(
        "oe3.proto",
        proto3("message Holder3 { optional Closed c = 1; }"),
    )]);
    assert_fatal(&out, &refusal("oe3.proto", "Holder3.c"));
}

#[test]
fn repeated_and_oneof_members_are_refused_too() {
    for body in [
        "message H { repeated Closed c = 1; }",
        "message H { oneof o { Closed c = 1; } }",
    ] {
        let out = refused(&[("oe3.proto", proto3(body))]);
        assert_fatal(&out, &refusal("oe3.proto", "H.c"));
    }
}

#[test]
fn the_first_field_in_declaration_order_is_named() {
    let body = "message H { optional Closed d = 2; optional Closed c = 1; }";
    let out = refused(&[("oe3.proto", proto3(body))]);
    assert_fatal(&out, &refusal("oe3.proto", "H.d"));
}

#[test]
fn the_fields_of_a_message_come_before_its_nested_messages() {
    let body = "message H { message In { optional Closed z = 1; } optional Closed c = 2; }";
    let out = refused(&[("oe3.proto", proto3(body))]);
    assert_fatal(&out, &refusal("oe3.proto", "H.c"));
}

#[test]
fn nested_messages_are_searched_in_depth_before_the_next_sibling() {
    let body = "message H { message A { message Deep { optional Closed d = 1; } } message B { optional Closed z = 1; } }";
    let out = refused(&[("oe3.proto", proto3(body))]);
    assert_fatal(&out, &refusal("oe3.proto", "H.A.Deep.d"));
}

#[test]
fn the_first_file_of_the_request_is_named_and_an_import_comes_first() {
    let both = |n: &str| proto3(&format!("message {n} {{ optional Closed c = 1; }}"));
    let files = [("a3.proto", both("A")), ("b3.proto", both("B"))];
    assert_fatal(&refused(&files), &refusal("a3.proto", "A.c"));
    let a = proto3("import \"probe/oe/v1/b3.proto\"; message A { optional Closed c = 1; }");
    let files = [("a3.proto", a), ("b3.proto", both("B"))];
    assert_fatal(&refused(&files), &refusal("b3.proto", "B.c"));
}

#[test]
fn a_file_that_is_only_imported_is_refused_too() {
    let tmp = Tmp::new();
    let top = tree(
        &tmp,
        "top",
        &[(
            "ok.proto",
            proto3("import \"probe/oe/v1/imp.proto\"; message Fine { int32 x = 1; }"),
        )],
    );
    let inc = tree(
        &tmp,
        "inc",
        &[
            ("oe.proto", CLOSED.to_string()),
            (
                "imp.proto",
                proto3("message Imp { optional Closed c = 1; }"),
            ),
        ],
    );
    let req = request_with(top, "target=wire,lock=", Some(inc));
    assert_fatal(&run(&req), &refusal("imp.proto", "Imp.c"));
}

#[test]
fn the_import_path_rules_and_the_target_are_looked_at_after() {
    let bad = proto3("message H { optional Closed c = 1; }");
    let out = run(&request(&[("oe3.proto", bad.clone())], ""));
    assert_fatal(&out, &refusal("oe3.proto", "H.c"));
    let out = run(&request(
        &[("oe3.proto", bad.clone())],
        "target=bogus,strict=bogus",
    ));
    assert_fatal(&out, &refusal("oe3.proto", "H.c"));
    let wrong = bad.replace("example.com/oe;oe", "foo");
    let out = refused(&[("oe3.proto", wrong)]);
    assert!(super::stderr(&out).contains("invalid Go import path \"foo\""));
}

#[test]
fn what_the_check_leaves_alone_still_runs() {
    let ext = "import \"google/protobuf/descriptor.proto\"; extend google.protobuf.FieldOptions { optional Closed xx = 50001; }";
    for body in [ext, "message H { int32 x = 1; }"] {
        let files = [("oe3.proto", proto3(body))];
        assert!(reaches_target(&request(&files, "target=wire,lock=")));
    }
    let own = "syntax = \"proto2\";\npackage probe.oe.v1;\noption go_package = \"example.com/p2;p2\";\nimport \"probe/oe/v1/oe.proto\";\nmessage P { optional Closed c = 1; }\n";
    assert!(reaches_target(&request(
        &[("p2.proto", own.to_string())],
        "target=wire,lock="
    )));
}
