//! The google.api reads of options_aip.go: field_behavior, resource and
//! resource_reference, from option bytes.

#[path = "options_support.rs"]
mod support;

use buffers_core::options::{Behavior, OptionError, aip};
use support::opt;

#[test]
fn behaviors_read_every_value_in_order() {
    let all: Vec<u8> = (1..=8).collect();
    let opts: Vec<_> = all
        .iter()
        .map(|b| opt(aip::FIELD_BEHAVIOR, &[*b]))
        .collect();
    let got = aip::behaviors(&opts).unwrap();
    use Behavior::*;
    assert_eq!(
        got,
        [
            Optional,
            Required,
            OutputOnly,
            InputOnly,
            Immutable,
            UnorderedList,
            NonEmptyDefault,
            Identifier
        ]
    );
    let names: Vec<String> = got.iter().map(ToString::to_string).collect();
    assert_eq!(
        names,
        [
            "OPTIONAL",
            "REQUIRED",
            "OUTPUT_ONLY",
            "INPUT_ONLY",
            "IMMUTABLE",
            "UNORDERED_LIST",
            "NON_EMPTY_DEFAULT",
            "IDENTIFIER"
        ]
    );
}

#[test]
fn behaviors_leave_out_what_is_not_a_behavior() {
    // 0 is FIELD_BEHAVIOR_UNSPECIFIED, 9 and 300 are numbers nobody declared.
    let opts = [
        opt(aip::FIELD_BEHAVIOR, &[0]),
        opt(aip::FIELD_BEHAVIOR, &[2]),
        opt(aip::FIELD_BEHAVIOR, &[9]),
        opt(aip::FIELD_BEHAVIOR, &[0xac, 0x02]),
    ];
    assert_eq!(aip::behaviors(&opts).unwrap(), [Behavior::Required]);
    assert_eq!(aip::behaviors(&[]).unwrap(), []);
    assert_eq!(Behavior::Unspecified.to_string(), "BEHAVIOR_UNSPECIFIED");
}

#[test]
fn behaviors_read_a_packed_value() {
    assert_eq!(
        aip::behaviors(&[opt(aip::FIELD_BEHAVIOR, &[2, 5])]).unwrap(),
        [Behavior::Required, Behavior::Immutable]
    );
}

#[test]
fn behaviors_that_do_not_decode_are_an_error() {
    let err = aip::behaviors(&[opt(aip::FIELD_BEHAVIOR, &[0x82])]).unwrap_err();
    assert_eq!(
        err.to_string(),
        "proto: cannot parse invalid wire-format data"
    );
    assert_eq!(
        err,
        aip::behaviors(&[opt(aip::FIELD_BEHAVIOR, &[0xff; 10])]).unwrap_err()
    );
}

#[test]
fn resource_reads_the_four_fields_and_leaves_name_field_empty() {
    let bytes = b"\x0a\x03a/B\x12\x03x/1\x12\x03y/2\x1a\x04name\x2a\x02bs\x32\x01b";
    let r = aip::resource_of(&[opt(aip::RESOURCE, bytes)])
        .unwrap()
        .unwrap();
    assert_eq!(r.type_, "a/B");
    assert_eq!(r.patterns, ["x/1", "y/2"]);
    assert_eq!(
        (
            r.singular.as_str(),
            r.plural.as_str(),
            r.name_field.as_str()
        ),
        ("b", "bs", "")
    );
}

#[test]
fn resource_absent_is_none_and_declared_empty_is_some() {
    assert_eq!(aip::resource_of(&[]).unwrap(), None);
    assert_eq!(aip::resource_of(&[opt(53001, b"\x08\x01")]).unwrap(), None);
    assert_eq!(
        aip::resource_of(&[opt(aip::RESOURCE, b"")]).unwrap(),
        Some(Default::default())
    );
}

#[test]
fn reference_prefers_child_type() {
    let get = |b: &[u8]| aip::reference_of(&[opt(aip::RESOURCE_REFERENCE, b)]).unwrap();
    assert_eq!(get(b"\x0a\x03a/B"), ("a/B".to_string(), false));
    assert_eq!(get(b"\x12\x03a/C"), ("a/C".to_string(), true));
    assert_eq!(get(b"\x0a\x03a/B\x12\x03a/C"), ("a/C".to_string(), true));
    assert_eq!(get(b""), (String::new(), false));
    assert_eq!(aip::reference_of(&[]).unwrap(), (String::new(), false));
}

#[test]
fn bad_bytes_give_the_text_of_the_go_tool() {
    let wire: OptionError = aip::resource_of(&[opt(aip::RESOURCE, b"\x0a\x09ab")]).unwrap_err();
    assert_eq!(
        wire.to_string(),
        "proto: cannot parse invalid wire-format data"
    );
    let utf8 = aip::reference_of(&[opt(aip::RESOURCE_REFERENCE, b"\x0a\x01\xff")]).unwrap_err();
    assert_eq!(utf8.to_string(), "string field contains invalid UTF-8");
}
