//! Ports of paths_test.go: path resolution and output directories.

use buffers::config::{self, Config, Entry};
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

/// Writes `body` as sub/buffers.yaml and loads it, returning the config and sub.
fn load_in_sub(body: &str) -> Result<(config::Config, String), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let sub = dir.path().join("sub");
    std::fs::create_dir_all(&sub)?;
    let path = write(&sub, body)?;
    let cfg = config::load(&path)?;
    Ok((cfg, sub.to_string_lossy().into_owned()))
}

#[test]
fn paths_resolve_against_the_config_file() -> Res {
    let body = "version: v1\nproto:\n  paths: [proto]\n  imports: [vendor]\n  descriptor_set: \"\"\nout: generated\nlock: generated/buffers.lock\ngenerate:\n  - target: capnp\n";
    let (cfg, sub) = load_in_sub(body)?;
    assert_eq!(cfg.proto.paths[0], format!("{sub}/proto"));
    assert_eq!(cfg.proto.imports[0], format!("{sub}/vendor"));
    assert_eq!(cfg.out, format!("{sub}/generated"));
    assert_eq!(cfg.lock, format!("{sub}/generated/buffers.lock"));
    Ok(())
}

#[test]
fn empty_lock_stays_empty() -> Res {
    let (cfg, _) = load_in_sub(MINIMAL)?;
    assert_eq!(cfg.lock, "", "an unset ledger must stay unset");
    Ok(())
}

#[test]
fn omitted_out_means_the_config_directory() -> Res {
    let (cfg, sub) = load_in_sub(&MINIMAL.replacen("out: generated\n", "", 1))?;
    assert_eq!(cfg.out, sub);
    assert_eq!(cfg.out_dir(&cfg.generate[0]), format!("{sub}/capnp"));
    Ok(())
}

#[test]
fn descriptor_set_resolves_and_proto_generate_does_not() -> Res {
    let body = "version: v1\nproto:\n  descriptor_set: d.binpb\n  generate: [a/b.proto]\ngenerate:\n  - target: ros\n";
    let (cfg, sub) = load_in_sub(body)?;
    assert_eq!(cfg.proto.descriptor_set, format!("{sub}/d.binpb"));
    assert_eq!(cfg.proto.generate, ["a/b.proto"]);
    Ok(())
}

#[test]
fn output_directories() {
    let cfg = Config {
        out: "gen".into(),
        ..Config::default()
    };
    let capnp = Entry {
        target: "capnp".into(),
        ..Entry::default()
    };
    assert_eq!(cfg.out_dir(&capnp), "gen/capnp");
    let schema = Entry {
        out: "schema".into(),
        ..capnp.clone()
    };
    assert_eq!(cfg.out_dir(&schema), "gen/schema");
    assert_eq!(cfg.lang_dir(&capnp, "go"), "gen/capnp-go");
    let custom = Entry {
        lang_out: "_lang/capnp".into(),
        ..capnp
    };
    assert_eq!(cfg.lang_dir(&custom, "go"), "gen/_lang/capnp/go");
}

#[test]
fn module_for_prefers_the_entry() {
    let cfg = Config {
        go_module: "example.com/base".into(),
        ..Config::default()
    };
    let plain = Entry {
        target: "capnp".into(),
        ..Entry::default()
    };
    assert_eq!(cfg.module_for(&plain), "example.com/base");
    let own = Entry {
        go_module: "example.com/capnp".into(),
        ..plain
    };
    assert_eq!(cfg.module_for(&own), "example.com/capnp");
}
