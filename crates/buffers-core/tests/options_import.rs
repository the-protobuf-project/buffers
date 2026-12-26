//! Ports of the cases of plugin/factory/source/protofile/options_test.go: an
//! annotation of an imported proto is read and not panicked on, and a
//! well-known type needs no import root.

#[path = "options_support.rs"]
mod support;

use buffers_core::options::aip;
use support::*;

/// google/api/resource.proto cut down to the fields read, with the real
/// numbers, as the Go test had it.
const GOOGLE_API_RESOURCE: &str = r#"syntax = "proto3";
package google.api;
import "google/protobuf/descriptor.proto";
option go_package = "google.golang.org/genproto/googleapis/api/annotations;annotations";
extend google.protobuf.MessageOptions {
  ResourceDescriptor resource = 1053;
}
message ResourceDescriptor {
  string type = 1;
  repeated string pattern = 2;
  string plural = 5;
  string singular = 6;
}
"#;

const THING: &str = r#"syntax = "proto3";
package a.v1;
import "google/api/resource.proto";

// Thing is a resource.
message Thing {
  option (google.api.resource) = {
    type: "a.example.com/Thing"
    pattern: "things/{thing}"
    singular: "thing"
    plural: "things"
  };
  string name = 1;
}
"#;

const READING: &str = r#"syntax = "proto3";
package a.v1;
import "google/protobuf/timestamp.proto";

// Reading has a time.
message Reading {
  google.protobuf.Timestamp read_time = 1;
}
"#;

#[test]
fn an_annotation_from_an_imported_proto_is_read_not_panicked_on() {
    let d = document(
        &[("a/v1/thing.proto", THING)],
        &[("google/api/resource.proto", GOOGLE_API_RESOURCE)],
    );
    let thing = msg(file(&d, "a/v1/thing.proto"), "a.v1.Thing");
    let r = thing
        .resource
        .as_ref()
        .expect("Thing's google.api.resource was not read");
    assert_eq!(r.node.name, "a.example.com/Thing");
    assert_eq!(r.singular, "thing");
    assert_eq!(r.plural, "things");
    assert_eq!(r.patterns, ["things/{thing}"]);
    // The same bytes through the option reader, as a plugin that is given them.
    let bytes = [
        &b"\x0a\x13a.example.com/Thing"[..],
        b"\x12\x0ethings/{thing}",
        b"\x32\x05thing",
        b"\x2a\x06things",
    ]
    .concat();
    let got = aip::resource_of(&[opt(aip::RESOURCE, &bytes)])
        .unwrap()
        .expect("resource");
    assert_eq!(
        (got.type_.as_str(), got.singular.as_str()),
        ("a.example.com/Thing", "thing")
    );
}

#[test]
fn a_well_known_type_needs_no_import_root() {
    let d = document(&[("a/v1/reading.proto", READING)], &[]);
    assert!(
        d.files.len() >= 2,
        "got {} files; the timestamp.proto dependency is missing",
        d.files.len()
    );
    assert!(d.file("google/protobuf/timestamp.proto").is_some());
}
