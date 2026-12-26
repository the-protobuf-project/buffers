//! Shared by the options_* tests: compiles protos with kiln and returns the IR
//! document of the request that kiln makes, as a plugin gets it.
#![allow(dead_code, clippy::expect_used)]

use kiln_abi::irv1::{Document, Enum, EnumValue, Field, File, Message, Method, Opt, Service};
use kiln_abi::plugintest;
use kiln_abi::pluginv1::Attachment;
use kiln_abi::prost::Message as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// A directory that goes away with the value.
struct Tmp(PathBuf);

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn put(dir: &std::path::Path, files: &[(&str, &str)]) {
    for (name, text) in files {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().expect("a file has a directory"))
            .expect("create directory");
        std::fs::write(path, text).expect("write proto");
    }
}

/// The directory of the buffers.v1 protos of this repository.
pub fn buffers_protos() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../protobuf")
}

/// The directory of the protos of the baseline case options.
pub fn baseline_options() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/_baseline/cases/options/proto")
}

/// Compiles the directory dir, whose protos may import those of `imports`.
pub fn document_of(dir: &std::path::Path, imports: &[PathBuf]) -> Document {
    let req = plugintest::request_with(dir, "", imports);
    let ctx = Attachment::decode(req.as_slice())
        .expect("attachment")
        .kiln_context
        .expect("context");
    serde_json::from_slice(&ctx.ir).expect("ir")
}

/// Writes protos and imports into temporary directories and compiles the protos;
/// buffers.v1 is always importable.
pub fn document(protos: &[(&str, &str)], imports: &[(&str, &str)]) -> Document {
    let root = std::env::temp_dir().join(format!(
        "buffers-options-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    let tmp = Tmp(root);
    put(&tmp.0.join("proto"), protos);
    put(&tmp.0.join("imports"), imports);
    document_of(
        &tmp.0.join("proto"),
        &[buffers_protos(), tmp.0.join("imports")],
    )
}

/// Compiles the protos of the baseline case options.
pub fn baseline_document() -> Document {
    document_of(&baseline_options(), &[buffers_protos()])
}

/// The file of the path.
pub fn file<'a>(d: &'a Document, path: &str) -> &'a File {
    d.file(path).unwrap_or_else(|| panic!("no file {path}"))
}

fn walk<'a>(ms: &'a [Message], out: &mut Vec<&'a Message>) {
    for m in ms {
        out.push(m);
        walk(&m.messages, out);
    }
}

/// The message with the full name, nested ones included.
pub fn msg<'a>(f: &'a File, name: &str) -> &'a Message {
    let mut all = Vec::new();
    walk(&f.messages, &mut all);
    all.into_iter()
        .find(|m| m.node.name == name)
        .unwrap_or_else(|| panic!("no message {name}"))
}

/// The field with the full name.
pub fn field<'a>(f: &'a File, message: &str, name: &str) -> &'a Field {
    let full = format!("{message}.{name}");
    msg(f, message)
        .fields
        .iter()
        .find(|x| x.node.name == full)
        .unwrap_or_else(|| panic!("no field {full}"))
}

/// The enum with the full name.
pub fn enum_<'a>(f: &'a File, name: &str) -> &'a Enum {
    f.enums
        .iter()
        .find(|e| e.node.name == name)
        .unwrap_or_else(|| panic!("no enum {name}"))
}

/// The value of an enum, by its full name.
pub fn value<'a>(e: &'a Enum, name: &str) -> &'a EnumValue {
    e.values
        .iter()
        .find(|v| v.node.name.ends_with(&format!(".{name}")))
        .unwrap_or_else(|| panic!("no value {name}"))
}

/// The service with the full name.
pub fn service<'a>(f: &'a File, name: &str) -> &'a Service {
    f.services
        .iter()
        .find(|s| s.node.name == name)
        .unwrap_or_else(|| panic!("no service {name}"))
}

/// The method of a service, by its short name.
pub fn method<'a>(s: &'a Service, name: &str) -> &'a Method {
    s.methods
        .iter()
        .find(|m| m.node.name.ends_with(&format!(".{name}")))
        .unwrap_or_else(|| panic!("no method {name}"))
}

/// An option as the IR lists it.
pub fn opt(number: i32, value: &[u8]) -> Opt {
    Opt {
        name: String::new(),
        number,
        value: value.to_vec(),
        span: None,
    }
}
