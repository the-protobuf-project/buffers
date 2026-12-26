//! The five targets: FlatBuffers, Cap'n Proto, Thrift, ROS 2 and Wire.
//!
//! Each target is one module with one entry, `render`, from a [`Request`] to the
//! files it writes. Every module starts as a single file that answers "not
//! implemented"; a target is filled by replacing `NAME.rs` with a directory
//! `NAME/mod.rs` that keeps the same public `render`, so this file is never
//! touched when a target is written.

use crate::graph::Schema;
use std::collections::BTreeMap;

/// Cap'n Proto.
pub mod capnp;
/// FlatBuffers.
pub mod flatbuffers;
/// ROS 2 interface definitions.
pub mod ros;
/// Thrift.
pub mod thrift;
/// Square Wire.
pub mod wire;

/// What a target renders from.
#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    /// The message graph of the run.
    pub schema: &'a Schema,
    /// The plugin parameters, as `key=value` pairs.
    pub params: &'a BTreeMap<String, String>,
}

/// One file a target writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    /// The path relative to the output directory, with forward slashes.
    pub path: String,
    /// The content.
    pub content: String,
}

/// What a target answers: the files it writes, or why it cannot.
pub type Rendered = Result<Vec<Output>, String>;

/// The five targets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// FlatBuffers.
    Flatbuffers,
    /// Cap'n Proto.
    Capnp,
    /// Thrift.
    Thrift,
    /// ROS 2.
    Ros,
    /// Square Wire.
    Wire,
}

impl Target {
    /// Every target, in the order the plugin lists them.
    pub const ALL: [Target; 5] = [
        Target::Flatbuffers,
        Target::Capnp,
        Target::Thrift,
        Target::Ros,
        Target::Wire,
    ];

    /// The name of the target as the `target=` parameter spells it.
    pub fn name(self) -> &'static str {
        match self {
            Target::Flatbuffers => "flatbuffers",
            Target::Capnp => "capnp",
            Target::Thrift => "thrift",
            Target::Ros => "ros",
            Target::Wire => "wire",
        }
    }

    /// Renders the request through this target.
    pub fn render(self, req: &Request<'_>) -> Rendered {
        match self {
            Target::Flatbuffers => flatbuffers::render(req),
            Target::Capnp => capnp::render(req),
            Target::Thrift => thrift::render(req),
            Target::Ros => ros::render(req),
            Target::Wire => wire::render(req),
        }
    }
}

/// The answer of a target that is not written yet.
pub fn not_implemented(target: &str) -> String {
    format!("the {target} target is not implemented")
}
