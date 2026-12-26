//! Ports of the Go `names` tests: Pascal, Camel, ScreamingSnake.

use buffers_core::naming::{camel, pascal, screaming_snake};

#[test]
fn pascal_cases() {
    for (i, w) in [
        ("point_cloud", "PointCloud"),
        ("sensor", "Sensor"),
        ("a_b_c", "ABC"),
        ("PointCloud", "PointCloud"),
        ("IMU", "IMU"),
        ("a__b", "AB"),
        ("_leading", "Leading"),
        ("trailing_", "Trailing"),
        ("", ""),
    ] {
        assert_eq!(pascal(i), w, "pascal({i:?})");
    }
}

#[test]
fn camel_cases() {
    for (i, w) in [
        ("display_name", "displayName"),
        ("name", "name"),
        ("rate_hz", "rateHz"),
        ("displayName", "displayName"),
        ("_value", "value"),
        ("__value", "value"),
        ("a__b", "aB"),
        ("", ""),
    ] {
        assert_eq!(camel(i), w, "camel({i:?})");
    }
}

#[test]
fn screaming_snake_cases() {
    for (i, w) in [
        ("SensorKind", "SENSOR_KIND"),
        ("HealthState", "HEALTH_STATE"),
        ("Color", "COLOR"),
        ("IMU", "IMU"),
        ("GPS", "GPS"),
        ("IMUReading", "IMU_READING"),
        ("HTTPStatus", "HTTP_STATUS"),
        ("GPSFixQuality", "GPS_FIX_QUALITY"),
        ("", ""),
    ] {
        assert_eq!(screaming_snake(i), w, "screaming_snake({i:?})");
    }
}

#[test]
fn screaming_snake_feeds_enum_prefix_stripping() {
    for (enum_name, value) in [
        ("SensorKind", "SENSOR_KIND_LIDAR"),
        ("HealthState", "HEALTH_STATE_DEGRADED"),
        ("IMU", "IMU_UNSPECIFIED"),
        ("GPSFixQuality", "GPS_FIX_QUALITY_RTK"),
    ] {
        let prefix = screaming_snake(enum_name) + "_";
        assert!(
            value.len() > prefix.len() && value.starts_with(&prefix),
            "{enum_name} -> {value}"
        );
    }
}
