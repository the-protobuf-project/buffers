//! The well-known type table, as the Go code has it.

use buffers_core::wellknown::{WellKnown, Wrapped, classify, is_null_value};

const NAMES: [(&str, WellKnown); 18] = [
    ("google.protobuf.Any", WellKnown::Any),
    ("google.protobuf.Timestamp", WellKnown::Timestamp),
    ("google.protobuf.Duration", WellKnown::Duration),
    ("google.protobuf.Struct", WellKnown::Struct),
    ("google.protobuf.Value", WellKnown::Value),
    ("google.protobuf.ListValue", WellKnown::ListValue),
    ("google.protobuf.NullValue", WellKnown::NullValue),
    ("google.protobuf.FieldMask", WellKnown::FieldMask),
    ("google.protobuf.Empty", WellKnown::Empty),
    ("google.protobuf.DoubleValue", WellKnown::DoubleValue),
    ("google.protobuf.FloatValue", WellKnown::FloatValue),
    ("google.protobuf.Int64Value", WellKnown::Int64Value),
    ("google.protobuf.UInt64Value", WellKnown::Uint64Value),
    ("google.protobuf.Int32Value", WellKnown::Int32Value),
    ("google.protobuf.UInt32Value", WellKnown::Uint32Value),
    ("google.protobuf.BoolValue", WellKnown::BoolValue),
    ("google.protobuf.StringValue", WellKnown::StringValue),
    ("google.protobuf.BytesValue", WellKnown::BytesValue),
];

#[test]
fn classify_and_name_round_trip() {
    for (n, w) in NAMES {
        assert_eq!(classify(n), w);
        assert_eq!(w.name(), n);
    }
    assert_eq!(classify("google.protobuf.Int64value"), WellKnown::None);
    assert_eq!(classify("foo.Any"), WellKnown::None);
    assert_eq!(WellKnown::None.name(), "none");
    assert_eq!(WellKnown::default(), WellKnown::None);
}

#[test]
fn wrappers_box_their_scalar() {
    let want = [
        (WellKnown::DoubleValue, Wrapped::Double),
        (WellKnown::FloatValue, Wrapped::Float),
        (WellKnown::Int64Value, Wrapped::Int64),
        (WellKnown::Uint64Value, Wrapped::Uint64),
        (WellKnown::Int32Value, Wrapped::Int32),
        (WellKnown::Uint32Value, Wrapped::Uint32),
        (WellKnown::BoolValue, Wrapped::Bool),
        (WellKnown::StringValue, Wrapped::String),
        (WellKnown::BytesValue, Wrapped::Bytes),
    ];
    for (w, k) in want {
        assert_eq!(w.wrapper(), Some(k));
    }
    for (_, w) in NAMES {
        if !want.iter().any(|(x, _)| *x == w) {
            assert_eq!(w.wrapper(), None, "{w:?}");
        }
    }
    assert_eq!(WellKnown::None.wrapper(), None);
}

#[test]
fn temporal_is_timestamp_and_duration() {
    for (_, w) in NAMES {
        assert_eq!(
            w.temporal(),
            matches!(w, WellKnown::Timestamp | WellKnown::Duration)
        );
    }
}

#[test]
fn null_value_needs_an_enum_field() {
    assert!(is_null_value(true, "google.protobuf.NullValue"));
    assert!(!is_null_value(false, "google.protobuf.NullValue"));
    assert!(!is_null_value(true, "google.protobuf.Empty"));
    assert!(!is_null_value(true, ""));
}
