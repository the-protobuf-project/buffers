//! The diagnostics the build itself makes: a packed layout that cannot be
//! honoured, an enum width that cannot hold a value, a bad file identifier, a
//! package split across ROS packages, and the way a strictness turns them into
//! an error. The texts are those of the Go code.

mod model;

use model::inline::schema_of;

/// A struct that holds a string.
const BAD_STRUCT: &str = r#"syntax = "proto3";
package t.v1;
import "buffers/v1/annotations.proto";
message Bad {
  option (buffers.v1.message) = {layout: LAYOUT_STRUCT};
  string label = 1;
}
"#;

#[test]
fn a_struct_with_a_string_is_reported_and_becomes_a_table() {
    let s = schema_of(&[("t/v1/bad.proto", BAD_STRUCT)]);
    assert_eq!(s.diags.len(), 1);
    let d = &s.diags[0];
    assert_eq!(d.rule.name(), "layout");
    assert_eq!(d.node, "t.v1.Bad");
    assert_eq!(
        d.message,
        "LAYOUT_STRUCT was requested but this message cannot be packed: field \"label\" is a string, which has no fixed size"
    );
    assert!(
        d.hint
            .starts_with("remove the layout option to emit an evolvable table")
    );
    assert_eq!(s.messages["t.v1.Bad"].layout.to_string(), "table");
}

/// Two messages, the outer sorting before the inner or after it.
fn nested(outer: &str, inner: &str) -> String {
    format!(
        r#"syntax = "proto3";
package t.v1;
import "buffers/v1/annotations.proto";
message {outer} {{
  option (buffers.v1.message) = {{layout: LAYOUT_STRUCT}};
  {inner} inner = 1;
}}
message {inner} {{ string s = 1; }}
"#
    )
}

#[test]
fn the_reason_of_a_message_visited_first_is_the_first_failing_field() {
    let s = schema_of(&[("t/v1/n.proto", &nested("A", "B"))]);
    assert_eq!(
        s.diags[0].message,
        "LAYOUT_STRUCT was requested but this message cannot be packed: field \"inner\" holds B, which cannot be packed: field \"s\" is a string, which has no fixed size"
    );
}

#[test]
fn the_reason_of_a_message_already_visited_is_the_general_form() {
    // B sorts before C, so B is memoized as not packable before C asks.
    let s = schema_of(&[("t/v1/n.proto", &nested("C", "B"))]);
    assert_eq!(
        s.diags[0].message,
        "LAYOUT_STRUCT was requested but this message cannot be packed: field \"inner\" holds B, which cannot be packed: B is not a fixed-size record"
    );
}

#[test]
fn a_message_that_contains_itself_has_no_fixed_size() {
    let src = nested("S", "S").replace("message S { string s = 1; }", "");
    let s = schema_of(&[("t/v1/n.proto", &src)]);
    assert!(s.diags[0].message.ends_with("field \"inner\" holds S, which cannot be packed: S contains itself, so it has no fixed size"));
}

#[test]
fn a_width_that_cannot_hold_a_value_is_reported() {
    let src = r#"syntax = "proto3";
package t.v1;
import "buffers/v1/annotations.proto";
enum Small {
  option (buffers.v1.enumeration) = {underlying: INT_WIDTH_UINT8};
  SMALL_ZERO = 0;
  SMALL_BIG = 300;
  SMALL_NEG = -1;
}
"#;
    let s = schema_of(&[("t/v1/e.proto", src)]);
    let msgs: Vec<(&str, &str)> = s
        .diags
        .iter()
        .map(|d| (d.node.as_str(), d.message.as_str()))
        .collect();
    assert_eq!(
        msgs,
        [
            (
                "t.v1.SMALL_BIG",
                "value 300 does not fit the declared underlying width (8-bit, 0 to 255)"
            ),
            (
                "t.v1.SMALL_NEG",
                "value -1 does not fit the declared underlying width (8-bit, 0 to 255)"
            ),
        ]
    );
    assert_eq!(
        s.diags[0].hint,
        "widen (buffers.v1.enumeration).underlying, or renumber the value"
    );
}

#[test]
fn a_file_identifier_that_is_not_four_bytes_is_reported() {
    let src = r#"syntax = "proto3";
package t.v1;
import "buffers/v1/annotations.proto";
option (buffers.v1.file) = {file_id: "ABCDE"};
message M { int32 a = 1; }
"#;
    let s = schema_of(&[("t/v1/f.proto", src)]);
    assert_eq!(s.diags.len(), 1);
    assert_eq!(s.diags[0].node, "t/v1/f.proto");
    assert_eq!(
        s.diags[0].message,
        "file_id \"ABCDE\" is 5 characters; a FlatBuffers file_identifier is exactly 4"
    );
}
