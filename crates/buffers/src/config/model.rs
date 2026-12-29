//! The typed model of buffers.yaml.

use serde::{Deserialize, Deserializer};

/// Reads a value, taking an explicit YAML null as the type's default, as the Go
/// decoder leaves a field zero for `key:` with nothing after it.
fn null_default<'de, D, T>(de: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(de)?.unwrap_or_default())
}

/// A whole buffers.yaml.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Pins the schema. Required, so a later incompatible change can be refused.
    #[serde(default, deserialize_with = "null_default")]
    pub version: String,
    /// Where the .proto sources are.
    #[serde(default, deserialize_with = "null_default")]
    pub proto: Proto,
    /// The root directory every target writes beneath, relative to the config
    /// file. Empty means the config file's own directory.
    #[serde(default, deserialize_with = "null_default")]
    pub out: String,
    /// The ordinal ledger's path, relative to the config file. Empty disables it.
    #[serde(default, deserialize_with = "null_default")]
    pub lock: String,
    /// The per-rule severity spec, spelled as in the plugin's `strict=` option.
    #[serde(default, deserialize_with = "null_default")]
    pub strict: String,
    /// The Go module generated Go code lives in; an entry may override it.
    #[serde(default, deserialize_with = "null_default")]
    pub go_module: String,
    /// The target renderings to perform.
    #[serde(default, deserialize_with = "null_default")]
    pub generate: Vec<Entry>,
}

/// The input tree.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proto {
    /// Directories of .proto files to generate from; each is also an import root.
    #[serde(default, deserialize_with = "null_default")]
    pub paths: Vec<String>,
    /// Import roots that are compiled but not generated from.
    #[serde(default, deserialize_with = "null_default")]
    pub imports: Vec<String>,
    /// A prebuilt FileDescriptorSet; when set, paths and imports are not read.
    #[serde(default, deserialize_with = "null_default")]
    pub descriptor_set: String,
    /// Narrows which files are generate-flagged, by proto path.
    #[serde(default, deserialize_with = "null_default")]
    pub generate: Vec<String>,
}

/// One target rendering.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The backend: flatbuffers, capnp, thrift, ros, wire, nanopb, erpc.
    #[serde(default, deserialize_with = "null_default")]
    pub target: String,
    /// This target's directory, relative to the config's out. Defaults to the target.
    #[serde(default, deserialize_with = "null_default")]
    pub out: String,
    /// The languages to compile the emitted schema into. Empty emits schema only.
    #[serde(default, deserialize_with = "null_default")]
    pub languages: Vec<String>,
    /// Where compiled language output goes, relative to the config's out.
    #[serde(default, deserialize_with = "null_default")]
    pub lang_out: String,
    /// Overrides the config's go_module for this entry.
    #[serde(default, deserialize_with = "null_default")]
    pub go_module: String,
}
