//! The command line of erpcgen, and the two things that are refused for Java before it
//! runs.

use super::support::seed;
use crate::erpc::args;
use crate::{ERPC, Request, extension, install_for, targets};

/// The command line for this schema and language, or the error.
fn line(schema: &str, language: &str) -> Result<Vec<String>, String> {
    let dir = seed(&[("services.erpc", schema)]);
    let request = Request {
        target: ERPC.into(),
        language: language.into(),
        schema_dir: dir.path(),
        out_dir: "OUT".into(),
        files: vec!["services.erpc".into()],
        flags: vec!["-p".into(), "a.b".into()],
        ..Request::default()
    };
    let made = args(&request).map_err(|e| e.to_string())?;
    Ok(made.into_iter().filter(|a| *a != dir.path()).collect())
}

const UINT64: &str = "program services\n\nstruct p_M {\n  list<uint64> all;\n}\n";
const UNION: &str = "struct p_M {\n  /// A uint64 here, and\n  union (o_case) {\n";

#[test]
fn each_language_has_the_name_erpcgen_gives_it() {
    for (language, generator) in [("c", "c"), ("python", "py"), ("java", "java")] {
        assert_eq!(
            line("struct p_M {\n  int32 a;\n}\n", language).unwrap(),
            [
                "-g",
                generator,
                "-o",
                "OUT",
                "-I",
                "-p",
                "a.b",
                "services.erpc"
            ]
        );
    }
    assert_eq!(
        line("", "go").unwrap_err(),
        "erpcgen has no generator for \"go\"; it supports: c, java, python"
    );
}

#[test]
fn java_is_refused_a_uint64_and_a_union_and_the_others_are_not() {
    let text = line(UINT64, "java").unwrap_err();
    assert!(
        text.starts_with("services.erpc:4: p_M has a uint64, which erpcgen has not for Java"),
        "{text}"
    );
    let text = line(UNION, "java").unwrap_err();
    assert!(
        text.starts_with("services.erpc:3: p_M has a union, which is a oneof in the proto"),
        "{text}"
    );
    for schema in [UINT64, UNION] {
        assert!(line(schema, "c").is_ok() && line(schema, "python").is_ok());
    }
}

#[test]
fn erpc_has_an_extension_and_an_install_and_is_not_in_the_doctors_first_table() {
    assert_eq!(extension(ERPC), ".erpc");
    let install = install_for(ERPC).unwrap();
    assert!(install.by.is_empty() && install.docs.contains("EmbeddedRPC/erpc"));
    assert_eq!(targets(), ["flatbuffers", "capnp", "thrift"]);
}
