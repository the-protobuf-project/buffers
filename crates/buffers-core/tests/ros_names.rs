//! The ROS name rules, ported from the Go tests of the package: the field-name
//! sanitizer, the flattening of nested names, and the package qualifier.

use buffers_core::targets::ros::names::{RosName, field_name, flatten, qualify};

#[test]
fn field_name_table() {
    for (input, want, why) in [
        ("name", "name", "plain"),
        ("display_name", "display_name", "snake_case passes through"),
        ("rate_hz", "rate_hz", "digits are legal"),
        ("DisplayName", "displayname", "uppercase is folded"),
        ("a__b", "a_b", "doubled underscores collapse"),
        ("_leading", "leading", "a leading underscore is dropped"),
        ("trailing_", "trailing", "a trailing underscore is dropped"),
        ("__both__", "both", "both ends"),
        ("2d_pose", "field_2d_pose", "a leading digit is prefixed"),
        ("_", "field", "only underscores"),
        ("", "field", "empty"),
        ("!!!", "field", "nothing survives sanitizing"),
    ] {
        assert_eq!(field_name(input), want, "field_name({input:?}): {why}");
    }
}

#[test]
fn field_name_output_is_always_legal() {
    for input in [
        "", "_", "__", "123", "a.b", "a-b", "a b", "ALLCAPS", "_x_", "x__y__z", "9", "_9a", "a!b@c",
    ] {
        let got = field_name(input);
        let bytes = got.as_bytes();
        assert!(!got.is_empty(), "field_name({input:?}) is empty");
        assert!(
            !bytes[0].is_ascii_digit(),
            "{input:?} -> {got:?} starts with a digit"
        );
        assert!(
            bytes[0] != b'_' && bytes[bytes.len() - 1] != b'_',
            "{input:?} -> {got:?} begins or ends with an underscore"
        );
        for (i, c) in bytes.iter().enumerate() {
            let ok = c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_';
            assert!(ok, "{input:?} -> {got:?} contains {:?}", *c as char);
            assert!(
                !(*c == b'_' && bytes.get(i + 1) == Some(&b'_')),
                "{input:?} -> {got:?} has doubled underscores"
            );
        }
    }
}

#[test]
fn flatten_joins_the_enclosing_names() {
    for (full, pkg, want) in [
        ("sensors.v1.Sensor", "sensors.v1", "Sensor"),
        ("sensors.v1.Sensor.Reading", "sensors.v1", "SensorReading"),
        ("sensors.v1.A.B.C", "sensors.v1", "ABC"),
        ("sensors.v1.point_cloud", "sensors.v1", "PointCloud"),
    ] {
        assert_eq!(flatten(full, pkg), want, "flatten({full:?}, {pkg:?})");
    }
}

#[test]
fn qualify_omits_the_own_package() {
    let name = |package: &str| RosName {
        package: package.into(),
        type_name: "Pose".into(),
    };
    assert_eq!(qualify(&name("sensors_msgs"), "sensors_msgs"), "Pose");
    assert_eq!(
        qualify(&name("geometry_msgs"), "sensors_msgs"),
        "geometry_msgs/Pose"
    );
    assert_eq!(qualify(&name(""), "sensors_msgs"), "Pose");
}
