//! The descriptor set input: reading it, and picking the files to generate from.

use super::inputs::is_dependency_only;
use crate::goio;
use kiln_abi::google::protobuf::FileDescriptorSet;
use kiln_abi::prost::Message;

/// A descriptor set read from disk.
#[derive(Debug, Clone, Default)]
pub struct SetPlan {
    /// The bytes of the set, handed to kiln as they are.
    pub bytes: Vec<u8>,
    /// The files the set holds, in its order.
    pub names: Vec<String>,
    /// The files to generate from.
    pub targets: Vec<String>,
}

/// Reads the set at `path` and picks what to generate: the files named by
/// `generate`, or else every file that is not somebody else's schema.
pub fn read_set(path: &str, generate: &[String]) -> Result<SetPlan, String> {
    let bytes = std::fs::read(path)
        .map_err(|e| format!("read descriptor set: {}", goio::read_error(path, &e)))?;
    let set = FileDescriptorSet::decode(bytes.as_slice()).map_err(|_| {
        format!("parse descriptor set {path}: proto: cannot parse invalid wire-format data")
    })?;
    let names: Vec<String> = set.file.iter().map(|f| f.name().to_string()).collect();
    let mut targets = generate.to_vec();
    if targets.is_empty() {
        targets = names
            .iter()
            .filter(|n| !is_dependency_only(n))
            .cloned()
            .collect();
    }
    if targets.is_empty() {
        return Err(format!(
            "descriptor set {path} contains no files to generate from"
        ));
    }
    if let Some(t) = targets.iter().find(|t| !names.contains(t)) {
        return Err(format!(
            "build plugin request: no descriptor for generated file: {t}"
        ));
    }
    Ok(SetPlan {
        bytes,
        names,
        targets,
    })
}
