//! The files that are built into the compiler, and how kiln is made to read
//! them.
//!
//! The old compiler looked a name up under the import roots first and then
//! among the standard imports it carried, so a config could name
//! `google/protobuf/timestamp.proto` in `generate` with no copy of it on
//! disk. kiln carries the same files but takes its inputs from disk, so a
//! small proto that imports them is compiled instead; its import brings the
//! built-in copy into the request, and the proto itself is dropped from it.
//! This is a way round kiln issue #122 (a built-in file cannot be an input).

use std::path::Path;

/// The name of the proto that imports the built-in files.
pub const STUB: &str = "buffers-builtin-imports.proto";

/// The files the old compiler carried as standard imports.
const STANDARD: [&str; 15] = [
    "google/protobuf/any.proto",
    "google/protobuf/api.proto",
    "google/protobuf/compiler/plugin.proto",
    "google/protobuf/descriptor.proto",
    "google/protobuf/duration.proto",
    "google/protobuf/empty.proto",
    "google/protobuf/field_mask.proto",
    "google/protobuf/go_features.proto",
    "google/protobuf/source_context.proto",
    "google/protobuf/struct.proto",
    "google/protobuf/timestamp.proto",
    "google/protobuf/type.proto",
    "google/protobuf/wrappers.proto",
    "google/protobuf/cpp_features.proto",
    "google/protobuf/java_features.proto",
];

/// Reports whether the old compiler knew `name` without a file on disk.
pub fn is_standard(name: &str) -> bool {
    STANDARD.contains(&name)
}

/// The proto that imports `names`.
fn stub_text(names: &[String]) -> String {
    let mut text = String::from("syntax = \"proto3\";\n");
    for n in names {
        text.push_str(&format!("import \"{n}\";\n"));
    }
    text
}

/// Writes the proto that imports `names` below `dir`. It returns the import
/// root to give kiln and the path of the proto.
pub fn write_stub(dir: &Path, names: &[String]) -> Result<(String, String), String> {
    let root = dir.join("builtin");
    std::fs::create_dir_all(&root).map_err(|e| format!("create {}: {e}", root.display()))?;
    let at = root.join(STUB);
    std::fs::write(&at, stub_text(names)).map_err(|e| format!("write {}: {e}", at.display()))?;
    Ok((
        root.to_string_lossy().into_owned(),
        at.to_string_lossy().into_owned(),
    ))
}
