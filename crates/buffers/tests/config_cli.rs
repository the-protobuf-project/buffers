//! The config errors of the recorded CLI runs (testdata/_baseline cases v-* and
//! missing-config), loaded as `buffers.yaml` from the working directory.
//!
//! The CLI prints `Error: ` before the text. Parse errors come from the YAML
//! library, so only their `parse buffers.yaml: ` prefix is asserted.

use buffers::config;
use std::error::Error;

/// Name, file body and the expected error text (a prefix for parse errors).
const CASES: &[(&str, &str, &str)] = &[
    (
        "v-both",
        "version: v1\nproto:\n  paths: [proto]\n  descriptor_set: d.binpb\nout: out\ngenerate:\n  - target: capnp\n",
        "buffers.yaml: 1 problem(s):\n  - proto sets both paths and descriptor_set; a descriptor set is already resolved, so paths would be ignored",
    ),
    (
        "v-dup",
        "version: v1\nproto:\n  paths: [proto]\nout: out\ngenerate:\n  - target: capnp\n  - target: capnp\n",
        "buffers.yaml: 1 problem(s):\n  - generate[1] writes to \"capnp\", which another entry already claims",
    ),
    (
        "v-dup-out",
        "version: v1\nproto:\n  paths: [proto]\nout: out\ngenerate:\n  - target: capnp\n    out: same\n  - target: ros\n    out: same\n",
        "buffers.yaml: 1 problem(s):\n  - generate[1] writes to \"same\", which another entry already claims",
    ),
    (
        "v-emptytarget",
        "version: v1\nproto:\n  paths: [proto]\nout: out\ngenerate:\n  - target: \"\"\n  - target: capnp\n",
        "buffers.yaml: 1 problem(s):\n  - generate[0].target is empty",
    ),
    (
        "v-multi",
        "version: v2\ngenerate: []\n",
        "buffers.yaml: 3 problem(s):\n  - generate is empty; name at least one target to render\n  - proto needs either paths (directories of .proto files) or descriptor_set (a prebuilt FileDescriptorSet)\n  - version \"v2\" is not supported by this build (expected \"v1\")",
    ),
    (
        "v-nogenerate",
        "version: v1\nproto:\n  paths: [proto]\nout: out\n",
        "buffers.yaml: 1 problem(s):\n  - generate is empty; name at least one target to render",
    ),
    (
        "v-noproto",
        "version: v1\nout: out\ngenerate:\n  - target: capnp\n",
        "buffers.yaml: 1 problem(s):\n  - proto needs either paths (directories of .proto files) or descriptor_set (a prebuilt FileDescriptorSet)",
    ),
    (
        "v-noversion",
        "proto:\n  paths: [proto]\nout: out\ngenerate:\n  - target: capnp\n",
        "buffers.yaml: 1 problem(s):\n  - version is required (\"v1\" is the only supported value)",
    ),
    (
        "v-null",
        "null\n",
        "buffers.yaml: 3 problem(s):\n  - generate is empty; name at least one target to render\n  - proto needs either paths (directories of .proto files) or descriptor_set (a prebuilt FileDescriptorSet)\n  - version is required (\"v1\" is the only supported value)",
    ),
    (
        "v-ver-only-space",
        "version: \"  \"\nproto:\n  paths: [proto]\ngenerate:\n  - target: capnp\n",
        "buffers.yaml: 1 problem(s):\n  - version is required (\"v1\" is the only supported value)",
    ),
    (
        "v-badversion",
        "version: v2\nproto:\n  paths: [proto]\nout: out\ngenerate:\n  - target: capnp\n",
        "buffers.yaml: 1 problem(s):\n  - version \"v2\" is not supported by this build (expected \"v1\")",
    ),
    (
        "v-unknownkey",
        "version: v1\nproto:\n  paths: [proto]\nbogus: 1\ngenerate:\n  - target: capnp\n",
        "parse buffers.yaml: ",
    ),
    (
        "v-wrongtype",
        "version: v1\ngenerate: x\n",
        "parse buffers.yaml: ",
    ),
    ("v-badyaml", "version: [\n", "parse buffers.yaml: "),
    ("v-empty", "", "parse buffers.yaml: "),
];

/// One test: the working directory is process-wide, so the cases run in turn.
#[test]
fn recorded_cli_errors() -> Result<(), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    std::env::set_current_dir(dir.path())?;

    let missing = config::load("").err().map(|e| e.to_string());
    assert_eq!(
        missing.as_deref(),
        Some("read buffers.yaml: open buffers.yaml: no such file or directory")
    );

    for (name, body, want) in CASES {
        std::fs::write("buffers.yaml", body)?;
        let got = config::load("buffers.yaml")
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        if want.starts_with("parse ") {
            assert!(got.starts_with(want), "{name}: got {got:?}");
        } else {
            assert_eq!(got, *want, "{name}");
        }
    }

    // v-version-q: a quoted version loads, and a bare name leaves paths as written.
    let quoted = "version: \"v1\"\nproto:\n  paths: [proto]\n  imports: [inc]\nout: out\ngenerate:\n  - target: capnp\n";
    std::fs::write("buffers.yaml", quoted)?;
    let cfg = config::load("")?;
    assert_eq!(
        (cfg.proto.paths[0].as_str(), cfg.proto.imports[0].as_str()),
        ("proto", "inc")
    );
    assert_eq!(cfg.out, "out");
    Ok(())
}
