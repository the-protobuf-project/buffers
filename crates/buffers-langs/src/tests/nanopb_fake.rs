//! The nanopb driver against a stand-in generator: its arguments, the descriptor
//! sets it is given, a missing generator with its hint, and a failure handed on.

use super::support::{TempDir, seed};
use crate::nanopb::run_nanopb_with;
use crate::{DescriptorSet, NANOPB, Request, extension, install_for, targets};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Writes a stand-in that records its working directory, its arguments and the
/// first set it is given in `record`, then exits with `code`.
fn fake(dir: &TempDir, record: &str, code: i32) -> PathBuf {
    let path = PathBuf::from(format!("{}/nanopb_generator", dir.path()));
    let body = format!(
        "#!/bin/sh\n{{ pwd; for a in \"$@\"; do echo \"$a\"; done; cat \"$6\"; }} > '{record}'\nexit {code}\n"
    );
    fs::write(&path, body).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// A request for C from a schema directory.
fn request(schema: &TempDir, out: &TempDir, language: &str) -> Request {
    Request {
        target: NANOPB.into(),
        language: language.into(),
        schema_dir: schema.path(),
        out_dir: format!("{}/gen", out.path()),
        ..Request::default()
    }
}

/// Two sets; the driver does not read them.
fn sets() -> Vec<DescriptorSet> {
    [("p/v1/a.proto", "set a"), ("p/v1/b.proto", "set b")]
        .map(|(path, bytes)| DescriptorSet {
            path: path.into(),
            bytes: bytes.into(),
        })
        .to_vec()
}

#[test]
fn the_generator_is_called_once_with_every_set_and_the_sets_are_removed() {
    let (schema, out, bin) = (
        seed(&[("p/v1/a.options", "")]),
        TempDir::new(),
        TempDir::new(),
    );
    let record = format!("{}/record", bin.path());
    let tool = fake(&bin, &record, 0);
    let find = |name: &str| (name == "nanopb_generator").then(|| tool.clone());
    run_nanopb_with(&request(&schema, &out, "c"), &sets(), &find).unwrap();
    let text = fs::read_to_string(&record).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let norm = |p: &str| p.strip_prefix("/private").unwrap_or(p).to_string();
    assert_eq!(norm(lines[0]), norm(&schema.path()), "working directory");
    let gen_dir = format!("{}/gen", out.path());
    let root = schema.path();
    assert_eq!(
        lines[1..6],
        ["-q", "-I", root.as_str(), "-D", gen_dir.as_str()]
    );
    assert!(lines[6].ends_with("/p/v1/a.proto.pb"), "{lines:?}");
    assert!(lines[7].ends_with("/p/v1/b.proto.pb"), "{lines:?}");
    assert_eq!(lines[8], "set a");
    assert!(!Path::new(lines[6]).exists(), "the sets are removed");
    assert!(fs::metadata(&gen_dir).unwrap().is_dir());
}

#[test]
fn a_missing_generator_names_the_target_and_the_install_line() {
    let (schema, out) = (TempDir::new(), TempDir::new());
    let msg = run_nanopb_with(&request(&schema, &out, "c"), &sets(), &|_| None)
        .unwrap_err()
        .to_string();
    let want = "nanopb_generator is not on PATH, and the nanopb target needs it to produce c.\n    install: ";
    assert!(msg.starts_with(want), "{msg}");
    assert!(msg.contains("pip install nanopb"), "{msg}");
}

#[test]
fn another_language_is_refused_before_the_generator_is_looked_for() {
    let (schema, out) = (TempDir::new(), TempDir::new());
    let msg = run_nanopb_with(&request(&schema, &out, "go"), &sets(), &|_| None)
        .unwrap_err()
        .to_string();
    assert_eq!(
        msg,
        "nanopb cannot emit \"go\"; nanopb_generator supports: c"
    );
}

#[test]
fn a_failing_generator_is_handed_on_with_the_protos_and_the_exit_status() {
    let (schema, out, bin) = (TempDir::new(), TempDir::new(), TempDir::new());
    let tool = fake(&bin, &format!("{}/record", bin.path()), 3);
    let msg = run_nanopb_with(&request(&schema, &out, "c"), &sets(), &|_| {
        Some(tool.clone())
    })
    .unwrap_err()
    .to_string();
    assert_eq!(
        msg,
        "nanopb_generator on p/v1/a.proto p/v1/b.proto: exit status 3"
    );
}

#[test]
fn nanopb_has_an_extension_and_an_install_and_is_not_in_the_doctors_first_table() {
    assert_eq!(extension(NANOPB), ".options");
    assert!(install_for(NANOPB).is_some());
    assert_eq!(targets(), ["flatbuffers", "capnp", "thrift"]);
}
