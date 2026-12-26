//! The annotation model: defaults, texts, errors and the rules of reading
//! options by number.

#[path = "options_support.rs"]
mod support;

use buffers_core::options::{
    AnnotationReader, FileAnnotations, IntWidth, Layout, NoAnnotations, Reader, Transport, decode,
    option_bytes, spellings,
};
use buffers_core::pb::{self, annotations};
use support::opt;

#[test]
fn no_annotations_reads_nothing() {
    let o = [opt(annotations::FILE, b"\x0a\x01a")];
    assert_eq!(
        NoAnnotations.read_file(&o).unwrap(),
        FileAnnotations::default()
    );
    assert_eq!(NoAnnotations.read_method(&o).unwrap(), Default::default());
}

#[test]
fn an_absent_or_unknown_option_is_the_default() {
    assert_eq!(Reader.read_file(&[]).unwrap(), FileAnnotations::default());
    let other = [opt(51000, b"\x0a\x01a"), opt(1053, b"\x0a\x01a")];
    assert_eq!(Reader.read_field(&other).unwrap(), Default::default());
    assert_eq!(Reader.read_service(&[]).unwrap().capnp_interface, None);
}

#[test]
fn a_node_reads_only_its_own_number() {
    // A field option on a file reads as no file option.
    assert_eq!(
        Reader
            .read_file(&[opt(annotations::FIELD, b"\x08\x01")])
            .unwrap(),
        FileAnnotations::default()
    );
}

#[test]
fn the_extension_numbers_are_the_ones_of_the_proto() {
    let n = [
        annotations::FILE,
        annotations::MESSAGE,
        annotations::FIELD,
        annotations::ENUMERATION,
    ];
    let m = [
        annotations::ENUM_VALUE,
        annotations::ONEOF,
        annotations::SERVICE,
        annotations::METHOD,
    ];
    assert_eq!(n, [53000, 53001, 53002, 53003]);
    assert_eq!(m, [53004, 53005, 53006, 53007]);
}

#[test]
fn the_same_option_twice_is_one_message() {
    let o = [
        opt(annotations::FILE, b"\x0a\x01a\x3a\x01x"),
        opt(annotations::FILE, b"\x0a\x01b\x3a\x01y"),
    ];
    let got = Reader.read_file(&o).unwrap();
    assert_eq!(got.namespace, "b");
    assert_eq!(got.includes, ["x", "y"]);
    assert_eq!(option_bytes(&o, annotations::FILE).unwrap().len(), 12);
    assert_eq!(option_bytes(&o, 1), None);
}

#[test]
fn unknown_enum_numbers_are_unspecified() {
    assert_eq!(
        Reader
            .read_message(&[opt(annotations::MESSAGE, b"\x10\x09")])
            .unwrap()
            .layout,
        Layout::Unspecified
    );
    assert_eq!(
        Reader
            .read_message(&[opt(annotations::MESSAGE, b"\x10\x01")])
            .unwrap()
            .layout,
        Layout::Table
    );
    assert_eq!(
        Reader
            .read_enum(&[opt(annotations::ENUMERATION, b"\x10\x09")])
            .unwrap()
            .underlying,
        IntWidth::Unspecified
    );
    assert_eq!(
        Reader
            .read_enum(&[opt(annotations::ENUMERATION, b"\x10\x08")])
            .unwrap()
            .underlying,
        IntWidth::Uint64
    );
    assert_eq!(
        Reader
            .read_method(&[opt(annotations::METHOD, b"\x18\x07")])
            .unwrap()
            .transport,
        Transport::Unspecified
    );
}

#[test]
fn a_negative_bound_stays_negative() {
    // max_len = -1 is a ten-byte varint; the walk clamps, not the reader.
    let v = [
        0x28, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01,
    ];
    assert_eq!(
        Reader
            .read_field(&[opt(annotations::FIELD, &v)])
            .unwrap()
            .max_len,
        -1
    );
}

#[test]
fn the_service_flags_tell_false_from_absent() {
    let get = |b: &[u8]| {
        Reader
            .read_service(&[opt(annotations::SERVICE, b)])
            .unwrap()
    };
    assert_eq!(get(b"\x10\x00").capnp_interface, Some(false));
    assert_eq!(get(b"\x20\x01").ros_service, Some(true));
    assert_eq!(get(b"\x08\x01").capnp_interface, None);
}

#[test]
fn bytes_that_do_not_decode_give_the_text_of_the_go_tool() {
    let truncated = Reader
        .read_file(&[opt(annotations::FILE, b"\x10\x80")])
        .unwrap_err();
    assert_eq!(
        truncated.to_string(),
        "proto: cannot parse invalid wire-format data"
    );
    let utf8 = Reader
        .read_file(&[opt(annotations::FILE, b"\x0a\x08\xffrobe.ns")])
        .unwrap_err();
    assert_eq!(utf8.to_string(), "string field contains invalid UTF-8");
    assert!(decode::<pb::FieldOptions>(b"\x28").is_err());
    assert!(decode::<pb::FieldOptions>(b"\x0a\x05a").is_err());
}

#[test]
fn the_names_in_diagnostics() {
    assert_eq!(
        [
            Layout::Table.to_string(),
            Layout::Struct.to_string(),
            Layout::Unspecified.to_string()
        ],
        ["table", "struct", "unspecified"]
    );
    assert_eq!(
        [
            Transport::Call.to_string(),
            Transport::Topic.to_string(),
            Transport::Action.to_string(),
            Transport::Unspecified.to_string()
        ],
        ["call", "topic", "action", "unspecified"]
    );
    let v = spellings();
    assert_eq!(v.field_ordinal, "(buffers.v1.field).ordinal");
    assert_eq!(v.field_fixed_len, "(buffers.v1.field).fixed_len");
    assert_eq!(v.enum_underlying, "(buffers.v1.enumeration).underlying");
    assert_eq!(v.method_skip, "(buffers.v1.method).skip");
    assert_eq!(v.file_ros_package, "(buffers.v1.file).ros_package");
}
