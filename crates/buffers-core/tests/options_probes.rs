//! The readers on the IR of proto3, proto2 and comment-only probes: real
//! option bytes of kiln, in files with and without the options.

#[path = "options_support.rs"]
mod support;

use buffers_core::options::{
    AnnotationReader, IntWidth, Layout, MessageAnnotations, Reader, Transport,
};
use support::*;

const P3: &str = r#"syntax = "proto3";
package probe.v1;
import "buffers/v1/annotations.proto";
option (buffers.v1.file) = {namespace: "probe.ns" capnp_id: 1234605616436508552};
enum Kind {
  option (buffers.v1.enumeration) = {underlying: INT_WIDTH_UINT8};
  KIND_UNSPECIFIED = 0;
  KIND_A = 1 [(buffers.v1.enum_value) = {ordinal: 5}];
  KIND_GONE = 7 [(buffers.v1.enum_value) = {skip: true}];
}
message Node {
  option (buffers.v1.message) = {fbs_root: true};
  string name = 1 [(buffers.v1.field) = {max_len: 32}];
  bytes blob = 536870911 [(buffers.v1.field) = {skip: true}];
}
message Req { string name = 1; }
service NodeService {
  option (buffers.v1.service) = {capnp_interface: true};
  rpc Get(Req) returns (Node) { option (buffers.v1.method) = {ordinal: 3}; }
  rpc Watch(Req) returns (stream Node);
}
"#;

const P2: &str = r#"syntax = "proto2";
package probe.legacy.v1;
import "buffers/v1/annotations.proto";
message Legacy {
  required string id = 1;
  optional int32 count = 2 [default = 7];
  optional Color color = 6 [default = RED, (buffers.v1.field) = {max_len: 4}];
}
enum Color { RED = 1; GREEN = 2; }
"#;

const CM: &str = r#"syntax = "proto3";
package probe.c.v1;
// Top detached.

// Leading line.
message A {
  // trailing b
  string a = 1;
  oneof pick {
    string x = 4;
    int32 y = 5;
  }
}
"#;

#[test]
fn proto3_file_enum_message_field_service_method() {
    let d = document(&[("probe/v1/all.proto", P3)], &[]);
    let f = file(&d, "probe/v1/all.proto");
    let file_a = Reader.read_file(&f.node.options).unwrap();
    assert_eq!(
        (file_a.namespace.as_str(), file_a.capnp_id),
        ("probe.ns", 1234605616436508552)
    );
    let kind = enum_(f, "probe.v1.Kind");
    assert_eq!(
        Reader.read_enum(&kind.node.options).unwrap().underlying,
        IntWidth::Uint8
    );
    assert_eq!(
        Reader
            .read_enum_value(&value(kind, "KIND_A").node.options)
            .unwrap()
            .ordinal,
        5
    );
    assert!(
        Reader
            .read_enum_value(&value(kind, "KIND_GONE").node.options)
            .unwrap()
            .skip
    );
    let node = Reader
        .read_message(&msg(f, "probe.v1.Node").node.options)
        .unwrap();
    assert_eq!((node.fbs_root, node.layout), (true, Layout::Unspecified));
    assert_eq!(
        Reader
            .read_field(&field(f, "probe.v1.Node", "name").node.options)
            .unwrap()
            .max_len,
        32
    );
    assert!(
        Reader
            .read_field(&field(f, "probe.v1.Node", "blob").node.options)
            .unwrap()
            .skip
    );
    let svc = service(f, "probe.v1.NodeService");
    assert_eq!(
        Reader
            .read_service(&svc.node.options)
            .unwrap()
            .capnp_interface,
        Some(true)
    );
    assert_eq!(
        Reader
            .read_method(&method(svc, "Get").node.options)
            .unwrap()
            .ordinal,
        3
    );
    let watch = Reader
        .read_method(&method(svc, "Watch").node.options)
        .unwrap();
    assert_eq!(watch.transport, Transport::Unspecified);
}

#[test]
fn proto2_default_next_to_a_buffers_option() {
    let d = document(&[("probe/legacy/v1/legacy.proto", P2)], &[]);
    let f = file(&d, "probe/legacy/v1/legacy.proto");
    assert_eq!(
        Reader
            .read_field(&field(f, "probe.legacy.v1.Legacy", "color").node.options)
            .unwrap()
            .max_len,
        4
    );
    assert_eq!(
        Reader
            .read_field(&field(f, "probe.legacy.v1.Legacy", "count").node.options)
            .unwrap()
            .max_len,
        0
    );
    assert_eq!(
        Reader.read_file(&f.node.options).unwrap(),
        Default::default()
    );
}

#[test]
fn a_file_without_options_reads_as_the_defaults() {
    let d = document(&[("probe/c/v1/c.proto", CM)], &[]);
    let f = file(&d, "probe/c/v1/c.proto");
    assert_eq!(
        Reader
            .read_message(&msg(f, "probe.c.v1.A").node.options)
            .unwrap(),
        MessageAnnotations::default()
    );
    assert_eq!(
        Reader
            .read_field(&field(f, "probe.c.v1.A", "a").node.options)
            .unwrap(),
        Default::default()
    );
    assert_eq!(
        msg(f, "probe.c.v1.A").oneofs.len(),
        1,
        "kiln lists no options of a oneof"
    );
}
