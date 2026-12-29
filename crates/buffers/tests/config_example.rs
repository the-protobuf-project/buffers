//! Loads examples/buffers.yaml and the starter config.

use buffers::config::{self, STARTER};
use std::error::Error;

/// The repository root, from this crate's manifest directory, as an absolute path
/// (Bazel gives the directory relative to the runfiles root).
fn root() -> std::path::PathBuf {
    let dir = std::path::absolute(env!("CARGO_MANIFEST_DIR")).unwrap_or_else(|e| panic!("{e}"));
    dir.join("../..")
}

#[test]
fn example_config_loads() -> Result<(), Box<dyn Error>> {
    let path = root().join("examples/buffers.yaml");
    let cfg = config::load(&path.to_string_lossy())?;
    let base = root().join("examples").canonicalize()?;
    let base = base.to_string_lossy();
    assert!(
        cfg.proto
            .descriptor_set
            .ends_with("/examples/descriptors.binpb")
    );
    assert!(cfg.proto.paths.is_empty());
    assert!(
        cfg.out.ends_with("/examples/generated"),
        "{} vs {base}",
        cfg.out
    );
    assert!(cfg.lock.ends_with("/examples/generated/buffers.lock"));
    assert_eq!(cfg.strict, "ordinal:error");
    let targets: Vec<&str> = cfg.generate.iter().map(|e| e.target.as_str()).collect();
    assert_eq!(
        targets,
        ["flatbuffers", "capnp", "thrift", "ros", "wire", "nanopb"]
    );
    assert_eq!(cfg.generate[0].languages.len(), 9);
    assert_eq!(cfg.generate[1].languages, ["c++", "go", "rust"]);
    assert_eq!(cfg.generate[0].lang_out, "_lang/flatbuffers");
    let module = "github.com/the-protobuf-project/buffers/examples/generated/_lang/capnp/go";
    assert_eq!(cfg.module_for(&cfg.generate[1]), module);
    assert_eq!(cfg.module_for(&cfg.generate[3]), "");
    Ok(())
}

#[test]
fn starter_config_loads() -> Result<(), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("buffers.yaml");
    std::fs::write(&path, STARTER)?;
    let cfg = config::load(&path.to_string_lossy())?;
    assert_eq!(cfg.strict, "ordinal:error");
    assert_eq!(cfg.generate.len(), 5);
    assert!(STARTER.starts_with("# buffers.yaml — what to render"));
    assert!(STARTER.ends_with("  - target: wire\n"));
    Ok(())
}
