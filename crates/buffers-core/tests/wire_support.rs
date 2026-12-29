//! Shared by the Wire tests: small graphs and a render call.

#![allow(dead_code)]

#[path = "model/mod.rs"]
mod model;
use buffers_core::graph::{File, Method, Options, Schema, Service};
use buffers_core::ledger::OrdinalSource;
use buffers_core::options::{Resource, Transport};
use buffers_core::provenance::Info;
use buffers_core::targets::{Answer, Request, Target};
use model::cases::build_case;

/// A graph with one message to point at, and the files given.
pub fn schema_with(files: Vec<File>) -> Schema {
    let mut s = build_case("proto3", &Options::default()).unwrap_or_else(|e| panic!("{e}"));
    s.files = files;
    s
}

/// The full name and the short name of some message of the graph.
pub fn some_message(s: &Schema) -> (String, String) {
    let m = s
        .messages
        .values()
        .next()
        .unwrap_or_else(|| panic!("no message"));
    (m.node.clone(), m.name.clone())
}

/// A helper of the Wire tests.
pub fn file(pkg: &str, jvm: &str) -> File {
    File {
        package: pkg.into(),
        jvm_package: jvm.into(),
        ..File::default()
    }
}

/// A helper of the Wire tests.
pub fn topic(name: &str, topic: &str, out: Option<&str>, doc: &str) -> Method {
    Method {
        node: format!("p.S.{name}"),
        name: name.into(),
        doc: doc.into(),
        parent: "p.S".into(),
        input: None,
        output: out.map(str::to_string),
        client_stream: false,
        server_stream: true,
        transport: Transport::Topic,
        topic: topic.into(),
        ros_name: name.into(),
        ordinal: 0,
        ordinal_source: OrdinalSource::Derived,
        pattern: "Custom".into(),
        targets: Vec::new(),
        skip: false,
    }
}

/// A helper of the Wire tests.
pub fn service(pkg: &str, name: &str, methods: Vec<Method>) -> Service {
    Service {
        node: format!("{pkg}.{name}"),
        name: name.into(),
        package: pkg.into(),
        file: String::new(),
        doc: String::new(),
        capnp_interface: false,
        capnp_id: 0,
        ros_service: false,
        erpc_id: 0,
        targets: Vec::new(),
        skip: false,
        methods,
    }
}

/// A helper of the Wire tests.
pub fn render(s: &Schema, lang: &str) -> Result<Answer, String> {
    let (info, langs) = (Info::default(), Vec::new());
    let req = Request {
        schema: s,
        info: &info,
        languages: &langs,
        go_module: "",
        lang,
    };
    Target::Wire.render(&req)
}

/// A helper of the Wire tests.
pub fn body(a: &Answer, i: usize) -> String {
    strip(&a.files[i].content)
}

/// A helper of the Wire tests.
pub fn strip(s: &str) -> String {
    // The banner is one block of comment lines; the file goes on after a blank one.
    s.split_once("\n\n")
        .map_or(String::new(), |(_, rest)| rest.to_string())
}

/// A resource of the given type, with nothing else set.
pub fn resource(type_: &str) -> Resource {
    Resource {
        type_: type_.into(),
        patterns: vec![],
        singular: String::new(),
        plural: String::new(),
        name_field: String::new(),
    }
}
