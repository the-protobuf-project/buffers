//! What flatcc refuses: each known limit is explained with the user's file, the
//! construct and flatcc's own line; any other message ends as every compiler's
//! failure does. The stand-in names the copy in its message, as flatcc does.

use super::support::{TempDir, seed, strings};
use crate::Request;
use crate::run::run_with;
use std::fs;
use std::os::unix::fs::PermissionsExt;

/// Runs a stand-in flatcc that says `message` about a.fbs and fails with 255.
/// `prefix` is put before the file name: the copy's directory, or nothing.
fn refused(message: &str, absolute: bool) -> (String, String) {
    refused_at("a.fbs", message, absolute)
}

/// As `refused`, for the schema `rel`, which flatcc names by its base name only.
fn refused_at(rel: &str, message: &str, absolute: bool) -> (String, String) {
    let schema = seed(&[(rel, "namespace n;\n")]);
    let out = TempDir::new();
    let bin = TempDir::new();
    let tool = format!("{}/flatcc", bin.path());
    let base = rel.rsplit('/').next().unwrap_or(rel);
    let at = if absolute {
        format!("$(pwd)/{rel}")
    } else {
        base.to_string()
    };
    let body = format!(
        "#!/bin/sh\necho \"{at}:2:11: error: {message}\" >&2\necho 'output failed' >&2\nexit 255\n"
    );
    fs::write(&tool, body).unwrap();
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    let request = Request {
        target: "flatbuffers".into(),
        language: "c".into(),
        schema_dir: schema.path(),
        out_dir: format!("{}/gen", out.path()),
        files: strings(&[rel]),
        ..Request::default()
    };
    let tool = std::path::PathBuf::from(tool);
    let err = run_with(&request, &|_| Some(tool.clone())).unwrap_err();
    (err.to_string(), schema.path())
}

#[test]
fn each_limit_names_the_file_the_construct_flatcc_and_its_line() {
    let cases = [
        (
            "'e': enum type requires an explicit initializer because it has no 0 value: a.fbs:1:19: 'E'",
            "an enum with no zero value",
        ),
        (
            "'Inner': symbol already defined here: a.fbs:1:20: 'Inner'",
            "two types of one name",
        ),
        ("'.': Declaration expected '{'", "a dotted type name"),
        (
            "'[': vector type can only be one-dimensional",
            "a vector of vectors",
        ),
        (
            "'google.protobuf.SourceContext': unknown type reference used with table field: a.fbs:1:24: 's'",
            "a reference to a type that no schema declares",
        ),
    ];
    for (message, construct) in cases {
        for absolute in [false, true] {
            let (err, schema) = refused(message, absolute);
            let line = format!("{schema}/a.fbs:2:11: error: {message}");
            let want = format!(
                "flatcc cannot compile {schema}/a.fbs: it has {construct}, which flatcc does not \
support and buffers does not work around; flatcc says: {line}"
            );
            assert_eq!(err, want);
        }
    }
}

#[test]
fn a_message_that_is_not_known_ends_as_any_compiler_does() {
    let (err, schema) = refused("'a': something new", true);
    let want = format!("flatcc -a -I {schema} -o ");
    assert!(err.starts_with(&want), "{err}");
    assert!(err.ends_with("a.fbs: exit status 255"), "{err}");
    assert!(
        !err.contains("buffers-flatcc-"),
        "the copy is not named: {err}"
    );
}

#[test]
fn a_file_flatcc_names_by_its_base_name_is_found_in_the_tree() {
    let (err, schema) = refused_at("p/v1/a.fbs", "'.': Declaration expected '{'", false);
    let want = format!(
        "flatcc cannot compile {schema}/p/v1/a.fbs: it has a dotted type name, which flatcc does \
not support and buffers does not work around; flatcc says: {schema}/p/v1/a.fbs:2:11: error: \
'.': Declaration expected '{{'"
    );
    assert_eq!(err, want);
}
