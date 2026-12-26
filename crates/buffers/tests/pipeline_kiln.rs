//! Finding kiln, refusing an old one, and rewriting its request.

use buffers::pipeline::kiln::{NO_KILN, check_version, locate_in, parse_version};
use buffers::pipeline::request::{Order, arrange};
use kiln_abi::google::protobuf::FileDescriptorProto;
use kiln_abi::google::protobuf::compiler::CodeGeneratorRequest;
use kiln_abi::prost::Message;
use std::ffi::OsString;

#[test]
fn a_missing_kiln_says_how_to_install_it() {
    let empty = OsString::from("/nonexistent-directory");
    let err = locate_in(None, Some(&empty)).err().unwrap_or_default();
    assert_eq!(err, NO_KILN);
    assert!(NO_KILN.contains("brew install --cask the-protobuf-project/tap/kiln"));
    assert!(NO_KILN.contains("set KILN to its path"));
    let err = locate_in(Some("/nonexistent/kiln"), None)
        .err()
        .unwrap_or_default();
    assert_eq!(
        err,
        "KILN is /nonexistent/kiln, which is no program to run: file not found"
    );
}

#[test]
fn kiln_is_found_on_the_path_or_by_the_variable() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let at = dir.path().join("kiln");
    std::fs::write(&at, "").unwrap_or_else(|e| panic!("write: {e}"));
    let path = OsString::from(dir.path());
    assert_eq!(locate_in(None, Some(&path)).ok(), Some(at.clone()));
    let named = at.to_string_lossy().into_owned();
    assert_eq!(locate_in(Some(&named), None).ok(), Some(at));
}

#[test]
fn a_kiln_older_than_0_4_4_is_refused_in_a_sentence() {
    assert_eq!(parse_version("kiln 0.4.4\n"), Some((0, 4, 4)));
    assert_eq!(parse_version("kiln v1.2.3-rc1"), Some((1, 2, 3)));
    for ok in [
        "kiln 0.4.4",
        "kiln 0.4.10",
        "kiln 0.5.0",
        "kiln 1.0.0",
        "kiln 0.0.0-dev",
    ] {
        assert_eq!(check_version(ok), Ok(()), "{ok}");
    }
    let err = check_version("kiln 0.3.0").err().unwrap_or_default();
    assert!(
        err.starts_with("kiln 0.3.0 is too old: buffers needs kiln 0.4.4 or newer"),
        "{err}"
    );
    let err = check_version("what").err().unwrap_or_default();
    assert!(err.starts_with("cannot tell the version of kiln"), "{err}");
}

/// A file descriptor with a name and imports.
fn file(name: &str, deps: &[&str]) -> FileDescriptorProto {
    FileDescriptorProto {
        name: Some(name.to_string()),
        dependency: deps.iter().map(|d| (*d).to_string()).collect(),
        ..FileDescriptorProto::default()
    }
}

/// A request that lists every file to generate, plus a field no one here knows.
fn request(files: Vec<FileDescriptorProto>) -> Vec<u8> {
    let names = files.iter().map(|f| f.name().to_string()).collect();
    let mut raw = CodeGeneratorRequest {
        file_to_generate: names,
        proto_file: files,
        ..Default::default()
    }
    .encode_to_vec();
    // Field 536870911, as kiln's Context travels.
    raw.extend_from_slice(&[0xfa, 0xff, 0xff, 0xff, 0x0f, 0x02, 0x08, 0x01]);
    raw
}

fn names(raw: &[u8]) -> (Vec<String>, Vec<String>) {
    let r = CodeGeneratorRequest::decode(raw).unwrap_or_default();
    (
        r.file_to_generate,
        r.proto_file.iter().map(|f| f.name().to_string()).collect(),
    )
}

#[test]
fn the_request_is_rewritten_to_the_files_and_order_of_the_old_compiler() {
    let raw = request(vec![
        file("c.proto", &[]),
        file("a.proto", &["b.proto"]),
        file("b.proto", &["c.proto"]),
    ]);
    let generate = vec!["a.proto".to_string()];
    let out = arrange(&raw, &generate, Order::Imports).unwrap_or_default();
    let (to_generate, files) = names(&out);
    assert_eq!(to_generate, ["a.proto"]);
    assert_eq!(files, ["c.proto", "b.proto", "a.proto"]);
    let context = [0xfa, 0xff, 0xff, 0xff, 0x0f, 0x02, 0x08, 0x01];
    assert!(
        out.windows(context.len()).any(|w| w == context),
        "the Context is kept"
    );
}

#[test]
fn a_given_order_wins_and_unlisted_files_follow() {
    let raw = request(vec![
        file("a.proto", &[]),
        file("b.proto", &[]),
        file("c.proto", &[]),
    ]);
    let given = vec!["c.proto".to_string(), "a.proto".to_string()];
    let out = arrange(&raw, &["b.proto".to_string()], Order::Given(&given)).unwrap_or_default();
    assert_eq!(names(&out).1, ["c.proto", "a.proto", "b.proto"]);
    assert!(arrange(&[0x0a, 0x05, 0x61], &[], Order::Imports).is_err());
}
