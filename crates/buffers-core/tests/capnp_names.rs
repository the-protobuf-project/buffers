//! The identifier rewriting every emitted name goes through, ported from the Go
//! package's `names_test.go`: same inputs, same expectations.
//!
//! It is worth testing alone because Cap'n Proto's grammar makes these rules a
//! parse requirement, and because the rewriting is invisible in a golden file:
//! `displayName` looks right whether it was derived or written by hand.

use buffers_core::targets::capnp::names::{cxx_namespace, enumerant, member, type_name};

#[test]
fn member_names() {
    for (input, want) in [
        ("name", "name"),
        ("display_name", "displayName"),
        ("observe_time", "observeTime"),
        ("rate_hz", "rateHz"),
        ("a", "a"),
        // Already camelCase passes through with its interior capitals intact.
        ("displayName", "displayName"),
        // Consecutive and trailing underscores produce no empty segments.
        ("a__b", "aB"),
        ("trailing_", "trailing"),
        // A name colliding with capnp's grammar is suffixed rather than emitted.
        ("union", "union_"),
        ("group", "group_"),
        ("interface", "interface_"),
        // Degenerate input still yields a legal identifier.
        ("", "field"),
        ("_", "field"),
    ] {
        assert_eq!(member(input), want, "member({input:?})");
    }
}

#[test]
fn type_names() {
    for (input, want) in [
        ("Sensor", "Sensor"),
        ("PointCloud", "PointCloud"),
        ("point_cloud", "PointCloud"),
        // An acronym keeps its shape; lowercasing it would be a rename.
        ("IMU", "IMU"),
        // A type shadowing a builtin is suffixed too.
        ("List", "List_"),
        ("Text", "Text_"),
        ("", "Type"),
    ] {
        assert_eq!(type_name(input), want, "type_name({input:?})");
    }
}

#[test]
fn enumerants() {
    for (en, value, want) in [
        // The AIP-126 case: the value repeats the enum name, and carrying that
        // through would read as SensorKind.sensorKindLidar.
        ("SensorKind", "SENSOR_KIND_UNSPECIFIED", "unspecified"),
        ("SensorKind", "SENSOR_KIND_LIDAR", "lidar"),
        ("SensorKind", "SENSOR_KIND_WHEEL_ENCODER", "wheelEncoder"),
        ("HealthState", "HEALTH_STATE_DEGRADED", "degraded"),
        // An acronym enum: the prefix is recognized.
        ("IMU", "IMU_UNSPECIFIED", "unspecified"),
        ("IMUReading", "IMU_READING_RAW", "raw"),
        // No prefix to strip: the value stands alone.
        ("Color", "RED", "red"),
        // Stripping would leave a digit first, which capnp rejects.
        ("Kind", "KIND_2D", "kind2d"),
        // Stripping would leave nothing at all.
        ("Kind", "KIND_", "kind"),
        // A stripped value colliding with the grammar is still suffixed.
        ("Mode", "MODE_UNION", "union_"),
    ] {
        assert_eq!(enumerant(en, value), want, "enumerant({en:?}, {value:?})");
    }
}

#[test]
fn cxx_namespaces() {
    for (input, want) in [
        ("sensors.v1", "sensors::v1"),
        ("a.b.c.d", "a::b::c::d"),
        ("flat", "flat"),
    ] {
        assert_eq!(cxx_namespace(input), want, "cxx_namespace({input:?})");
    }
}
