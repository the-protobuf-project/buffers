//! What the graph keeps of the files that the request only imports: their
//! comments, and the file each imported type points to, as protokit's
//! `Message.File` does. Both ways a plugin gets its input are tried: with kiln
//! as the host, and with protoc or buf as the host, where kiln is started on
//! the request's descriptors.

mod model;

use buffers_core::graph::{Options, Schema};
use model::inline::build_via;

/// The imported file: it sets `(buffers.v1.file)` and carries comments.
const DEP: &str = r#"// File comment of dep.
syntax = "proto3";

package probe.dep.v1;

import "buffers/v1/annotations.proto";

option go_package = "example.com/dep/gen;depalias";
option java_package = "com.example.dep";
option (buffers.v1.file) = {
  namespace: "dep.ns"
  ros_package: "dep_ros"
  jvm_package: "dep.jvm"
  file_id: "DEP1"
  file_extension: "dep"
};

// A thing of dep.
message Thing {
  // The label of a thing.
  string label = 1;
  // Either of two.
  oneof pick {
    // The first.
    int32 a = 2;
    int32 b = 3;
  }
}

// The color of dep.
enum Color {
  // Nothing.
  COLOR_UNSPECIFIED = 0;
  // Red as can be.
  COLOR_RED = 1;
}
"#;

/// The generated file, which uses the types of the imported one.
const MAIN: &str = r#"syntax = "proto3";

package probe.main.v1;

import "probe/v1/dep.proto";

message Holder {
  probe.dep.v1.Thing thing = 1;
  probe.dep.v1.Color color = 2;
  repeated probe.dep.v1.Thing things = 3;
}

service Svc {
  rpc Get(probe.dep.v1.Thing) returns (Holder);
}
"#;

/// Builds the graph of the probe in one of the two ways.
fn schema(detached: bool) -> Schema {
    let main = [("probe/v1/main.proto", MAIN)];
    let dep = [("probe/v1/dep.proto", DEP)];
    build_via(&main, &dep, &Options::default(), detached).unwrap_or_else(|e| panic!("{e}"))
}

/// Runs a check in both ways, naming the way when it fails.
fn both(check: impl Fn(&Schema)) {
    for detached in [false, true] {
        let s = schema(detached);
        let way = if detached {
            "protoc as host"
        } else {
            "kiln as host"
        };
        eprintln!("{way}");
        check(&s);
    }
}

#[test]
fn an_imported_message_keeps_the_comments_of_itself_and_its_fields() {
    both(|s| {
        let m = s.message("probe.dep.v1.Thing").expect("Thing is indexed");
        assert_eq!(m.doc, "A thing of dep.");
        assert_eq!(
            m.field("label").map(|f| f.doc.as_str()),
            Some("The label of a thing.")
        );
        assert_eq!(m.field("a").map(|f| f.doc.as_str()), Some("The first."));
        assert_eq!(m.field("b").map(|f| f.doc.as_str()), Some(""));
    });
}

#[test]
fn an_imported_oneof_enum_and_value_keep_their_comments() {
    both(|s| {
        let m = s.message("probe.dep.v1.Thing").expect("Thing is indexed");
        assert_eq!(m.oneofs[0].doc, "Either of two.");
        let e = s.enum_("probe.dep.v1.Color").expect("Color is indexed");
        assert_eq!(e.doc, "The color of dep.");
        let docs: Vec<&str> = e.values.iter().map(|v| v.doc.as_str()).collect();
        assert_eq!(docs, ["Nothing.", "Red as can be."]);
    });
}

#[test]
fn an_imported_file_keeps_its_comment() {
    both(|s| {
        let f = s
            .file("probe/v1/dep.proto")
            .expect("the imported file is kept");
        assert_eq!(f.doc, "File comment of dep.");
    });
}

#[test]
fn an_imported_type_points_to_its_file_with_the_options_of_that_file() {
    both(|s| {
        assert_eq!(s.files.len(), 1, "only the generated file is listed");
        let m = s.message("probe.dep.v1.Thing").expect("Thing is indexed");
        let f = s.file_of_message(m).expect("the file of Thing");
        let got = (f.path.as_str(), f.package.as_str(), f.generate);
        assert_eq!(got, ("probe/v1/dep.proto", "probe.dep.v1", false));
        assert_eq!(
            (f.namespace.as_str(), f.ros_package.as_str()),
            ("dep.ns", "dep_ros")
        );
        assert_eq!(f.jvm_package, "dep.jvm");
        assert_eq!(
            (f.go_import.as_str(), f.go_package.as_str()),
            ("example.com/dep/gen", "depalias")
        );
        assert_eq!(
            (f.identifier.as_str(), f.extension.as_str()),
            ("DEP1", "dep")
        );
        assert_eq!(f.messages, ["probe.dep.v1.Thing"]);
        assert_eq!(f.enums, ["probe.dep.v1.Color"]);
        assert!(f.services.is_empty() && f.imports.is_empty());
        let e = s.enum_("probe.dep.v1.Color").expect("Color is indexed");
        assert_eq!(
            s.file_of_enum(e).map(|f| f.path.as_str()),
            Some("probe/v1/dep.proto")
        );
    });
}

#[test]
fn the_generated_file_is_found_by_the_same_accessor() {
    both(|s| {
        let m = s
            .message("probe.main.v1.Holder")
            .expect("Holder is indexed");
        let f = s.file_of_message(m).expect("the file of Holder");
        assert!(f.generate);
        assert_eq!(
            (f.ros_package.as_str(), f.namespace.as_str()),
            ("probe_main_v1", "probe.main.v1")
        );
        assert_eq!(f.imports, ["probe/v1/dep.proto"]);
    });
}

// The old tool, v0.2.4, printed these lines for the same protos under protoc:
//   ros          dep_ros/Thing thing
//   flatbuffers  thing:dep.ns.Thing (id: 0);
//   capnp        using Dep = import "/probe/v1/dep.capnp";  thing @0 :Dep.Thing;
//   thrift       include "probe/v1/dep.thrift"  1: optional dep.Thing thing
// and, in the ROS service, the comments of the imported fields: "The label of
// a thing." and "The first.". They come from the file of the imported type, so
// these are the values a target reads through the accessor.
#[test]
fn what_the_old_tool_printed_comes_from_these_values() {
    both(|s| {
        let m = s
            .message("probe.main.v1.Holder")
            .expect("Holder is indexed");
        let thing = m.field("thing").expect("thing");
        let dep = s
            .message(&thing.message)
            .and_then(|t| s.file_of_message(t))
            .expect("dep");
        assert_eq!(format!("{}/Thing", dep.ros_package), "dep_ros/Thing");
        assert_eq!(format!("{}.Thing", dep.namespace), "dep.ns.Thing");
        assert_eq!(dep.path, "probe/v1/dep.proto");
    });
}
