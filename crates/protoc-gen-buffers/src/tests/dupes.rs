//! Files that share a name: both are in the response, as with the Go plugin,
//! and the host gives the verdict.

use super::{response, run, stderr};
use crate::dupes::{attach, hold, reset};
use crate::seam::OutFile;
use kiln_abi::plugintest;
use std::collections::HashSet;
use std::path::Path;

fn file(name: &str, content: &str) -> OutFile {
    OutFile {
        name: name.into(),
        content: content.into(),
    }
}

#[test]
fn files_with_distinct_names_pass_through() {
    reset();
    let files = vec![file("a", "1"), file("b", "2")];
    assert_eq!(hold(files.clone()), files);
    assert_eq!(attach(vec![1, 2]), Ok(vec![1, 2]));
}

#[test]
fn a_duplicate_name_holds_every_file_back_in_order() {
    reset();
    assert!(hold(vec![file("a", "1"), file("b", "2"), file("a", "3")]).is_empty());
    let bytes = attach(Vec::new()).unwrap_or_default();
    let resp = <kiln_abi::google::protobuf::compiler::CodeGeneratorResponse as kiln_abi::prost::Message>::decode(
        bytes.as_slice(),
    )
    .unwrap_or_default();
    let got: Vec<_> = resp.file.iter().map(|f| (f.name(), f.content())).collect();
    assert_eq!(got, [("a", "1"), ("b", "2"), ("a", "3")]);
}

#[test]
fn the_ros_collision_reaches_the_response_twice() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/_baseline/cases/ros-collide/proto");
    let req = plugintest::request_with(dir, "target=ros,lock=", None::<&Path>);
    let out = run(&req);
    let resp = response(&out);
    assert_eq!(resp.error, None, "{}", stderr(&out));
    let names: Vec<&str> = resp.file.iter().map(|f| f.name()).collect();
    let distinct: HashSet<&str> = names.iter().copied().collect();
    assert!(distinct.len() < names.len(), "{names:?}");
}
