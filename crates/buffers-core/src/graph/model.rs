//! The root of the graph: one build's whole result, and the files in it.

use super::{Enum, Message, Service};
use crate::diag::Diagnostic;
use crate::ledger::Lock;
use std::collections::BTreeMap;

/// One build's result. The graph has no pointers: a reference to another node
/// is its full proto name, resolved through the indexes below.
#[derive(Clone, Debug)]
pub struct Schema {
    /// The generate-flagged files, in the order the request supplied them. A
    /// file that is only imported contributes its types to the indexes but is
    /// not listed: emitting a schema for a dependency would put someone else's
    /// types in this module's output directory.
    pub files: Vec<File>,
    /// The files the request only imports, by path. Go keeps each one as the
    /// `File` of its messages, built the same way as a generated one but with
    /// no services and no imports of its own, so a target can ask an imported
    /// type's file for its ROS package, namespace, JVM package or Go import path.
    pub imported: BTreeMap<String, File>,
    /// Every message the build has seen, generated or imported, by full proto name.
    pub messages: BTreeMap<String, Message>,
    /// Every enum, indexed the same way.
    pub enums: BTreeMap<String, Enum>,
    /// The ordinal ledger this build recorded. Never absent: a first run has an
    /// empty one.
    pub lock: Lock,
    /// The recoverable problems, in the stable order of [`crate::diag::sort_diags`].
    pub diags: Vec<Diagnostic>,
}

impl Schema {
    /// The file of the given path, generated or only imported.
    pub fn file(&self, path: &str) -> Option<&File> {
        self.files
            .iter()
            .find(|f| f.path == path)
            .or_else(|| self.imported.get(path))
    }

    /// The file declaring the message: Go's `Message.File`.
    pub fn file_of_message(&self, m: &Message) -> Option<&File> {
        self.file(&m.file)
    }

    /// The file declaring the enum: Go's `Enum.File`.
    pub fn file_of_enum(&self, e: &Enum) -> Option<&File> {
        self.file(&e.file)
    }

    /// The message with the given full proto name.
    pub fn message(&self, name: &str) -> Option<&Message> {
        self.messages.get(name)
    }

    /// The enum with the given full proto name.
    pub fn enum_(&self, name: &str) -> Option<&Enum> {
        self.enums.get(name)
    }
}

/// One import statement of a .proto file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dependency {
    /// The path of the imported file.
    pub path: String,
    /// Whether it is an `import public`.
    pub public: bool,
}

/// One .proto file and the per-target names it carries.
#[derive(Clone, Debug, Default)]
pub struct File {
    /// The path, such as `sensors/v1/sensors.proto`.
    pub path: String,
    /// The proto package, such as `sensors.v1`.
    pub package: String,
    /// The leading comment of the file, as prose.
    pub doc: String,
    /// The FlatBuffers namespace and the Cap'n Proto C++ namespace; the package by default.
    pub namespace: String,
    /// The ROS 2 package; the proto package with underscores by default.
    pub ros_package: String,
    /// The JVM package for Wire: `java_package`, then the proto package.
    pub jvm_package: String,
    /// The Go import path of `go_package`, without an `;alias`; empty when none.
    pub go_import: String,
    /// The Go package name: the alias, or else the last path segment.
    pub go_package: String,
    /// The Cap'n Proto file id, declared or derived from the path.
    pub capnp_id: u64,
    /// The FlatBuffers file_identifier: four characters or empty.
    pub identifier: String,
    /// The FlatBuffers file_extension, without a dot.
    pub extension: String,
    /// Extra FlatBuffers include lines beyond those derived from the imports.
    pub includes: Vec<String>,
    /// Whether the request asked for this file's output. It gates slots and
    /// diagnostics, not indexing.
    pub generate: bool,
    /// The proto paths of the files whose types this file's own types reference,
    /// sorted. An import that contributes no type is left out.
    pub imports: Vec<String>,
    /// Every import statement of the file, in the order written, the ones that
    /// contribute no type included. A target that hands the .proto itself to
    /// another generator needs them; `imports` is for the ones that emit a schema.
    pub dependencies: Vec<Dependency>,
    /// The top-level messages, by full name; nested ones are reached through
    /// `Message::nested`.
    pub messages: Vec<String>,
    /// The top-level enums, by full name.
    pub enums: Vec<String>,
    /// The services the file declares.
    pub services: Vec<Service>,
}
