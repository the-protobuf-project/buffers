//! The probe the FlatBuffers, Thrift and Cap'n Proto tests of imported files
//! share: a file that sets `(buffers.v1.file)` options and a file that uses its
//! types, the same two files the v0.2.4 runs below were made from.
#![allow(dead_code)]

/// The imported file: file options, a nested message and a nested enum.
pub const DEP: &str = r##"syntax = "proto3";

package dep.v1;

import "buffers/v1/annotations.proto";

option go_package = "example.com/dep/gen;depalias";
option java_package = "com.example.dep";
option (buffers.v1.file) = {
  namespace: "dep.ns"
  capnp_id: -4611686018427387904
  ros_package: "dep_ros"
  jvm_package: "dep.jvm"
  file_id: "DEPX"
  file_extension: "dep"
};

// A thing of dep.
message Thing {
  // The label of a thing.
  string label = 1;
  int32 size = 2;

  // A part nested in a thing.
  message Part {
    int32 weight = 1;
  }
  enum Mode {
    MODE_UNSPECIFIED = 0;
    MODE_FAST = 1;
  }
}

// The color of dep.
enum Color {
  COLOR_UNSPECIFIED = 0;
  COLOR_RED = 1;
}
"##;

/// The generated file: fields, a map, a oneof and a service using the types of
/// the imported one.
pub const MAIN: &str = r##"syntax = "proto3";

package a.v1;

import "dep/v1/dep.proto";

message Holder {
  dep.v1.Thing thing = 1;
  dep.v1.Color color = 2;
  repeated dep.v1.Thing things = 3;
  map<string, dep.v1.Thing> by_name = 4;
  dep.v1.Thing.Part part = 5;
  dep.v1.Thing.Mode mode = 6;
  oneof pick {
    dep.v1.Thing first = 7;
    dep.v1.Color second = 8;
    int32 third = 9;
  }
}

service Svc {
  rpc Get(dep.v1.Thing) returns (Holder);
  rpc Put(Holder) returns (dep.v1.Thing);
}
"##;
