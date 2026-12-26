//! Port of the Go `names_test.go` of the Thrift target: identifiers, type
//! names and union names.

use buffers_core::targets::thrift::langs::normalize_lang;
use buffers_core::targets::thrift::names::{ident, type_name, union_name};

#[test]
fn ident_leaves_proto_names_alone() {
    for name in [
        "display_name",
        "ORDER_STATE_SHIPPED",
        "GetOrder",
        "total_cents",
        "_value",
        "Delete",
        "List",
        "UNION",
    ] {
        assert_eq!(ident(name), name, "{name}");
    }
}

#[test]
fn ident_suffixes_reserved_words() {
    let cases = [
        ("union", "union_"),
        ("list", "list_"),
        ("binary", "binary_"),
        ("from", "from_"),
        ("class", "class_"),
        ("", "field"),
        ("endif", "endif_"),
        ("endwhile", "endwhile_"),
        ("endforeach", "endforeach_"),
        ("enddeclare", "enddeclare_"),
        ("__FILE__", "__FILE___"),
        ("BEGIN", "BEGIN_"),
        ("END", "END_"),
    ];
    for (input, want) in cases {
        assert_eq!(ident(input), want, "{input:?}");
    }
}

#[test]
fn type_name_flattens_nesting() {
    let cases = [
        ("sensors.v1.Sensor", "sensors.v1", "Sensor"),
        (
            "sensors.v1.Sensor.Calibration",
            "sensors.v1",
            "SensorCalibration",
        ),
        ("sensors.v1.A.B.C", "sensors.v1", "ABC"),
        ("sensors.v1.point_cloud", "sensors.v1", "PointCloud"),
    ];
    for (full, pkg, want) in cases {
        assert_eq!(type_name(full, pkg), want, "{full}");
    }
}

#[test]
fn union_name_agrees_with_flatbuffers_at_top_level() {
    assert_eq!(union_name("Reading", "payload"), "ReadingPayload");
    assert_eq!(
        union_name("SensorCalibration", "source"),
        "SensorCalibrationSource"
    );
}

#[test]
fn normalize_lang_resolves_aliases() {
    let cases = [
        ("python", "py"),
        ("rust", "rs"),
        ("c++", "cpp"),
        ("csharp", "netstd"),
        ("go", "go"),
        ("java", "java"),
        ("unknown", "unknown"),
    ];
    for (input, want) in cases {
        assert_eq!(normalize_lang(input), want, "{input}");
    }
}

#[test]
fn a_reserved_type_name_and_the_empty_name_are_guarded() {
    assert_eq!(type_name("p.list", "p"), "List");
    assert_eq!(type_name("p.", "p"), "Type");
    assert_eq!(union_name("", "struct"), "Struct");
}
