//! Port of the Go `types_test.go` of the Thrift target: the projection of proto
//! kinds, the notes and diagnostics of the lossy ones, and the modifiers.

use buffers_core::diag::Rule;
use buffers_core::graph::{Field, Kind};
use buffers_core::options::Behavior;
use buffers_core::targets::thrift::structs::modifier;
use buffers_core::targets::thrift::types::{effective_kind, notes, scalar, unsigned_diag};
use buffers_core::wellknown::WellKnown;

/// A field of a kind, with the node the diagnostics name.
fn field(kind: Kind) -> Field {
    Field::new("pkg.M.f", "f", 1, kind)
}

#[test]
fn scalar_keeps_width_and_sign() {
    let cases = [
        (Kind::Double, "double"),
        (Kind::Float, "double"),
        (Kind::Int32, "i32"),
        (Kind::Sint32, "i32"),
        (Kind::Sfixed32, "i32"),
        (Kind::Int64, "i64"),
        (Kind::Sint64, "i64"),
        (Kind::Sfixed64, "i64"),
        (Kind::Uint32, "i32"),
        (Kind::Fixed32, "i32"),
        (Kind::Uint64, "i64"),
        (Kind::Fixed64, "i64"),
        (Kind::Bool, "bool"),
    ];
    for (kind, want) in cases {
        let (got, _) = scalar(kind).unwrap_or_else(|| panic!("{kind} is not a scalar"));
        assert_eq!(got, want, "{kind}");
    }
}

#[test]
fn lossy_kinds_carry_a_note_and_exact_ones_do_not() {
    for kind in [
        Kind::Float,
        Kind::Uint32,
        Kind::Fixed32,
        Kind::Uint64,
        Kind::Fixed64,
    ] {
        assert!(
            !scalar(kind).map_or(String::new(), |s| s.1).is_empty(),
            "{kind}"
        );
    }
    for kind in [Kind::Int32, Kind::Int64, Kind::Bool, Kind::Double] {
        assert!(scalar(kind).is_some_and(|s| s.1.is_empty()), "{kind}");
    }
}

#[test]
fn unsigned_is_diagnosed() {
    for kind in [Kind::Uint32, Kind::Uint64, Kind::Fixed32, Kind::Fixed64] {
        let d = unsigned_diag(&field(kind)).unwrap_or_else(|| panic!("{kind}: no diagnostic"));
        assert_eq!(d.rule, Rule::Target, "{kind}");
    }
    assert!(unsigned_diag(&field(Kind::Int64)).is_none());
}

#[test]
fn the_modifier_follows_proto3_presence() {
    let mut optional = field(Kind::Int32);
    optional.optional = true;
    let mut repeated = field(Kind::Message);
    repeated.repeated = true;
    let mut arm = field(Kind::String);
    arm.oneof = Some("p.M.choice".to_string());
    let cases = [
        ("bare scalar", field(Kind::Int32), ""),
        ("explicit optional", optional, " optional"),
        ("message", field(Kind::Message), " optional"),
        ("repeated message", repeated, ""),
        ("map", field(Kind::Map), ""),
        ("oneof arm", arm, " optional"),
    ];
    for (name, f, want) in cases {
        assert_eq!(modifier(&f), want, "{name}");
    }
}

#[test]
fn required_is_never_emitted() {
    let mut f = field(Kind::String);
    f.behavior.push(Behavior::Required);
    assert!(!modifier(&f).contains("required"));
    let notes = notes(&f);
    assert!(notes.join(" ").contains("AIP-203"), "{notes:?}");
}

#[test]
fn a_wrapper_carries_the_wrapped_kinds_caveats() {
    let mut boxed = field(Kind::Message);
    boxed.message = "google.protobuf.UInt32Value".to_string();
    boxed.well_known = WellKnown::Uint32Value;
    assert_eq!(effective_kind(&boxed), Kind::Uint32);
    assert!(unsigned_diag(&boxed).is_some());
    assert!(notes(&boxed).join(" ").contains("unsigned"));

    let mut float = field(Kind::Message);
    float.well_known = WellKnown::FloatValue;
    assert!(unsigned_diag(&float).is_none());
    let n = notes(&float);
    assert!(
        n.first()
            .is_some_and(|s| s.contains("32-bit floating point")),
        "{n:?}"
    );
}

#[test]
fn the_unsigned_note_names_the_actual_kind() {
    let cases = [
        (Kind::Uint32, "uint32"),
        (Kind::Fixed32, "fixed32"),
        (Kind::Uint64, "uint64"),
        (Kind::Fixed64, "fixed64"),
    ];
    for (kind, want) in cases {
        let note = scalar(kind).map_or(String::new(), |s| s.1);
        assert!(note.contains(&format!("`{want}`")), "{kind}: {note}");
    }
}
