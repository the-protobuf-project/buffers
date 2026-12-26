//! One test for each buffers.v1 extension number, on the IR that kiln makes of
//! the protos of the baseline case options: 53004 to 53007.

#[path = "options_support.rs"]
mod support;

use buffers_core::options::{
    AnnotationReader, EnumValueAnnotations, MethodAnnotations, OneofAnnotations, Reader, Transport,
    oneof_from_bytes,
};
use support::*;

#[test]
fn ext_53004_enum_value() {
    let d = baseline_document();
    let level = enum_(file(&d, "probe/opt/v1/opt.proto"), "probe.opt.v1.Level");
    let read = |n: &str| {
        Reader
            .read_enum_value(&value(level, n).node.options)
            .unwrap()
    };
    assert_eq!(read("LEVEL_LOW").ordinal, 4);
    assert_eq!(read("LEVEL_HIGH").ordinal, 2);
    assert!(read("LEVEL_OFF").skip);
    assert_eq!(read("LEVEL_UNSPECIFIED"), EnumValueAnnotations::default());
}

#[test]
fn ext_53005_oneof_from_bytes() {
    // union_type = "ShapeU"; the IR does not carry this option.
    let got = oneof_from_bytes(b"\x0a\x06ShapeU").unwrap();
    assert_eq!(
        got,
        OneofAnnotations {
            union_name: "ShapeU".into(),
            skip: false
        }
    );
    assert!(oneof_from_bytes(b"\x10\x01").unwrap().skip);
    assert_eq!(oneof_from_bytes(b"").unwrap(), OneofAnnotations::default());
    // Given the option as an IR option, the reader reads it by its number.
    assert_eq!(
        Reader
            .read_oneof(&[opt(53005, b"\x0a\x06ShapeU")])
            .unwrap()
            .union_name,
        "ShapeU"
    );
    assert_eq!(Reader.read_oneof(&[]).unwrap(), OneofAnnotations::default());
}

#[test]
fn ext_53006_service() {
    let d = baseline_document();
    let f = file(&d, "probe/opt/v1/svc.proto");
    let read = |n: &str| Reader.read_service(&service(f, n).node.options).unwrap();
    let svc = read("probe.opt.v1.Svc");
    assert_eq!(
        (svc.capnp_interface, svc.capnp_id, svc.ros_service),
        (Some(true), 1311768467294899697, None)
    );
    let ros = read("probe.opt.v1.RosSvc");
    assert_eq!((ros.ros_service, ros.capnp_interface), (Some(true), None));
    assert_eq!(ros.targets, ["ros", "capnp"]);
    assert_eq!(read("probe.opt.v1.NoIface").capnp_interface, Some(false));
    assert!(read("probe.opt.v1.SkipSvc").skip);
}

#[test]
fn ext_53007_method() {
    let d = baseline_document();
    let svc = service(file(&d, "probe/opt/v1/svc.proto"), "probe.opt.v1.Svc");
    let read = |n: &str| Reader.read_method(&method(svc, n).node.options).unwrap();
    let call = read("Call");
    assert_eq!((call.ordinal, call.transport), (3, Transport::Call));
    let publish = read("Publish");
    assert_eq!(
        (
            publish.transport,
            publish.topic.as_str(),
            publish.ros_name.as_str()
        ),
        (Transport::Topic, "/opt/pub", "std_msgs/String")
    );
    let act = read("Act");
    assert_eq!((act.transport, act.ordinal), (Transport::Action, 9));
    assert!(read("Hidden").skip);
    assert_eq!(read("OnlyRos").targets, ["ros"]);
    assert_eq!(read("Plain"), MethodAnnotations::default());
}
