//! Editions in a descriptor set: the old tool refused edition 2024 only when it
//! compiled source, so a set that carries 2023 or 2024 files is taken as it is.

use buffers::pipeline::build::schema;
use buffers::pipeline::inputs::Input;
use buffers::pipeline::kiln;
use buffers_core::graph::Options;
use kiln_abi::google::protobuf::field_descriptor_proto::{Label, Type};
use kiln_abi::google::protobuf::{
    DescriptorProto, Edition, FieldDescriptorProto, FileDescriptorProto, FileDescriptorSet,
};
use kiln_abi::prost::Message;

/// A set of one file in the given edition, with one message of one field.
fn set(edition: Edition) -> Vec<u8> {
    let field = FieldDescriptorProto {
        name: Some("s".into()),
        number: Some(1),
        label: Some(Label::Optional as i32),
        r#type: Some(Type::String as i32),
        json_name: Some("s".into()),
        ..FieldDescriptorProto::default()
    };
    let file = FileDescriptorProto {
        name: Some("probe/ed/v1/ed.proto".into()),
        package: Some("probe.ed.v1".into()),
        message_type: vec![DescriptorProto {
            name: Some("Ed".into()),
            field: vec![field],
            ..DescriptorProto::default()
        }],
        syntax: Some("editions".into()),
        edition: Some(edition as i32),
        ..FileDescriptorProto::default()
    };
    FileDescriptorSet { file: vec![file] }.encode_to_vec()
}

/// Builds the graph of a set in the given edition.
fn build(edition: Edition) -> Result<usize, String> {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let at = dir.path().join("set.binpb");
    std::fs::write(&at, set(edition)).unwrap_or_else(|e| panic!("write: {e}"));
    let kiln = kiln::locate().unwrap_or_else(|e| panic!("these tests run kiln: {e}"));
    let input = Input {
        descriptor_set: at.to_string_lossy().into_owned(),
        ..Input::default()
    };
    let s = schema(&input, &Options::default(), Some(&kiln))?;
    Ok(s.files.len())
}

#[test]
fn a_set_in_edition_2023_is_read() {
    assert_eq!(build(Edition::Edition2023), Ok(1));
}

#[test]
fn a_set_in_edition_2024_is_read_and_not_refused() {
    assert_eq!(build(Edition::Edition2024), Ok(1));
}
