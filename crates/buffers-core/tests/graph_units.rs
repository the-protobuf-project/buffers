//! The small pure parts of the graph: kinds, integer widths, map entry names,
//! method classes, target lists and the rendering of a comment.

use buffers_core::graph::{IntWidthExt, Kind, allows, classify_method, doc_of, entry_name};
use buffers_core::options::IntWidth;

#[test]
fn the_ranges_of_the_widths_wrap_as_the_go_ones_do() {
    assert_eq!(IntWidth::Int8.range(), (-128, 127));
    assert_eq!(IntWidth::Uint8.range(), (0, 255));
    assert_eq!(IntWidth::Int16.range(), (-32768, 32767));
    assert_eq!(IntWidth::Uint32.range(), (0, 4_294_967_295));
    assert_eq!(IntWidth::Int64.range(), (i64::MIN, i64::MAX));
    assert_eq!(IntWidth::Uint64.range(), (0, i64::MAX));
    assert_eq!(
        IntWidth::Unspecified.range(),
        (i64::from(i32::MIN), i64::from(i32::MAX))
    );
}

#[test]
fn an_unspecified_width_is_the_signed_32_bits_of_proto() {
    assert_eq!(
        (IntWidth::Unspecified.bits(), IntWidth::Unspecified.signed()),
        (32, true)
    );
    assert_eq!(
        (IntWidth::Uint16.bits(), IntWidth::Uint16.signed()),
        (16, false)
    );
    assert_eq!(
        (IntWidth::Uint64.code(), IntWidth::Uint64.name()),
        (8, "uint64")
    );
}

#[test]
fn a_name_the_kinds_do_not_know_is_a_message() {
    assert_eq!(Kind::from_ir("sfixed64"), Kind::Sfixed64);
    assert_eq!(Kind::from_ir("group"), Kind::Message);
    assert_eq!(Kind::from_ir("a.b.C"), Kind::Message);
    assert_eq!(Kind::Sint32.name(), "sint32");
    assert!(Kind::Double.numeric() && !Kind::Bool.numeric());
}

#[test]
fn the_entry_of_a_map_is_named_as_protoc_names_it() {
    assert_eq!(entry_name("my_map_"), "MyMapEntry");
    assert_eq!(entry_name("a__b"), "ABEntry");
    assert_eq!(entry_name("_lead"), "LeadEntry");
    assert_eq!(entry_name("labels"), "LabelsEntry");
}

#[test]
fn a_method_takes_the_class_of_its_longest_matching_prefix_in_go_order() {
    assert_eq!(classify_method("BatchGetBooks"), "BatchGet");
    assert_eq!(classify_method("GetBook"), "Get");
    assert_eq!(classify_method("UndeleteBook"), "Undelete");
    assert_eq!(classify_method("Publish"), "Custom");
}

#[test]
fn an_empty_target_list_allows_every_target() {
    let list = vec!["capnp".to_string()];
    assert!(allows(&[], "ros"));
    assert!(allows(&list, "capnp"));
    assert!(!allows(&list, "ros"));
}

#[test]
fn a_comment_loses_its_markers_and_its_trailing_blank_lines() {
    assert_eq!(doc_of(""), "");
    assert_eq!(doc_of("// one\n//  two\n//\n"), "one\n two");
    assert_eq!(doc_of("  //x\n\n"), "x");
}
