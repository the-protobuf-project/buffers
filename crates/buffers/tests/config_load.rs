//! Ports of config_test.go: loading and validating buffers.yaml.

use buffers::config::{self, ConfigError};
use std::error::Error;
use std::path::Path;

type Res = Result<(), Box<dyn Error>>;

/// Writes a config body as buffers.yaml in `dir` and returns its path.
fn write(dir: &Path, body: &str) -> Result<String, Box<dyn Error>> {
    let path = dir.join("buffers.yaml");
    std::fs::write(&path, body)?;
    Ok(path.to_string_lossy().into_owned())
}

const MINIMAL: &str =
    "version: v1\nproto:\n  paths: [proto]\nout: generated\ngenerate:\n  - target: capnp\n";

/// Loads a body and returns the error text, or an empty string on success.
fn load_err(body: &str) -> Result<String, Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let path = write(dir.path(), body)?;
    Ok(config::load(&path)
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default())
}

#[test]
fn load_minimal() -> Res {
    let dir = tempfile::tempdir()?;
    let cfg = config::load(&write(dir.path(), MINIMAL)?)?;
    assert_eq!(cfg.generate.len(), 1);
    assert_eq!(cfg.generate[0].target, "capnp");
    Ok(())
}

#[test]
fn version_is_required_and_checked() -> Res {
    assert!(!load_err(&MINIMAL.replacen("version: v1\n", "", 1))?.is_empty());
    assert!(!load_err(&MINIMAL.replacen("version: v1", "version: v99", 1))?.is_empty());
    Ok(())
}

#[test]
fn proto_source_must_be_unambiguous() -> Res {
    let neither = "version: v1\nout: generated\ngenerate:\n  - target: capnp\n";
    assert!(!load_err(neither)?.is_empty());
    let both = "version: v1\nproto:\n  paths: [proto]\n  descriptor_set: set.binpb\nout: generated\ngenerate:\n  - target: capnp\n";
    let err = load_err(both)?;
    assert!(err.contains("descriptor_set"), "{err}");
    Ok(())
}

#[test]
fn two_entries_cannot_claim_one_directory() -> Res {
    let body = "version: v1\nproto:\n  paths: [proto]\nout: generated\ngenerate:\n  - target: capnp\n    out: shared\n  - target: ros\n    out: shared\n";
    assert!(!load_err(body)?.is_empty());
    Ok(())
}

#[test]
fn unknown_field_is_rejected() -> Res {
    let body = MINIMAL.replacen("out: generated", "out: generated\nstrictt: true", 1);
    let err = load_err(&body)?;
    assert!(err.contains("strictt"), "{err}");
    Ok(())
}

#[test]
fn unknown_field_in_nested_blocks_is_rejected() -> Res {
    for body in [
        MINIMAL.replacen("paths: [proto]", "paths: [proto]\n  bogus: 1", 1),
        MINIMAL.replacen("- target: capnp", "- target: capnp\n    bogus: 1", 1),
    ] {
        assert!(
            load_err(&body)?.starts_with("parse "),
            "unknown nested key must be a parse error"
        );
    }
    Ok(())
}

#[test]
fn validation_reports_every_problem_at_once() -> Res {
    let err = load_err("version: v99\nout: generated\ngenerate: []\n")?;
    for want in ["version", "proto", "generate"] {
        assert!(err.contains(want), "error does not mention {want}: {err}");
    }
    Ok(())
}

#[test]
fn missing_file_is_an_error() -> Res {
    let dir = tempfile::tempdir()?;
    let missing = dir
        .path()
        .join("absent.yaml")
        .to_string_lossy()
        .into_owned();
    assert!(matches!(
        config::load(&missing),
        Err(ConfigError::Read { .. })
    ));
    Ok(())
}

#[test]
fn nulls_and_numbers_read_as_in_go() -> Res {
    let dir = tempfile::tempdir()?;
    let body = "version: v1\nproto:\n  paths: [proto]\n  imports:\nout:\nlock: ~\ngenerate:\n  - target: capnp\n    languages:\n";
    let cfg = config::load(&write(dir.path(), body)?)?;
    assert!(cfg.proto.imports.is_empty() && cfg.generate[0].languages.is_empty());
    Ok(())
}
