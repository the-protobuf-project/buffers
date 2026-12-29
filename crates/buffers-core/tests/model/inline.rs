//! Builds the graph of protos written in a test, as a plugin run would.

use super::cases::baseline;
use buffers_core::graph::{Options, Schema, build};
use kiln_abi::plugin::Options as PluginOptions;
use kiln_abi::plugintest;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Makes the directory names of the tests apart.
static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Writes files under a directory.
fn put(dir: &Path, files: &[(&str, &str)]) {
    for (name, text) in files {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap_or(dir)).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(&path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }
}

/// A `google/api/field_info.proto` with the real numbers, which the baseline
/// include directory lacks.
pub const FIELD_INFO: (&str, &str) = (
    "google/api/field_info.proto",
    r#"syntax = "proto3";
package google.api;
import "google/protobuf/descriptor.proto";
extend google.protobuf.FieldOptions { FieldInfo field_info = 291403980; }
message FieldInfo {
  enum Format { FORMAT_UNSPECIFIED = 0; UUID4 = 1; IPV4 = 2; IPV6 = 3; IPV4_OR_IPV6 = 4; }
  Format format = 1;
}
"#,
);

/// Builds the graph of the protos, which may import buffers.v1, the google.api
/// protos of the baseline and the `imports`, which come first; every one of `protos` is generated.
pub fn build_of(
    protos: &[(&str, &str)],
    imports: &[(&str, &str)],
    opts: &Options,
) -> Result<Schema, String> {
    build_via(protos, imports, opts, false)
}

/// Does what [`build_of`] does; with `detached` the request has no Context, as
/// protoc and buf send it, so the plugin has kiln compile its descriptors.
pub fn build_via(
    protos: &[(&str, &str)],
    imports: &[(&str, &str)],
    opts: &Options,
    detached: bool,
) -> Result<Schema, String> {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let root: PathBuf =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("inline-{}-{n}", std::process::id()));
    put(&root.join("proto"), protos);
    put(&root.join("imports"), imports);
    let include = baseline().join("include");
    let mut req = plugintest::request_with(root.join("proto"), "", [root.join("imports"), include]);
    if detached {
        req = plugintest::detach(&req);
    }
    let mut out = None;
    plugintest::generate(&PluginOptions::default(), &req, |g| {
        out = Some(build(g, opts));
        Ok(())
    });
    let _ = std::fs::remove_dir_all(&root);
    out.unwrap_or_else(|| Err("the generator did not run".to_string()))
}

/// Builds the graph of the protos with the ledger off and no strictness.
pub fn schema_of(protos: &[(&str, &str)]) -> Schema {
    build_of(protos, &[], &Options::default()).unwrap_or_else(|e| panic!("{e}"))
}
