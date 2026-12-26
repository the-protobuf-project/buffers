//! The seam: the one place where the message graph and the targets are called.

use crate::params::Params;
use buffers_core::diag::{Diagnostic, Strictness};
use buffers_core::ledger::Lock;
use kiln_abi::plugin::Gen;

/// The target names, in the order the plugin lists them.
pub const TARGET_NAMES: [&str; 5] = ["capnp", "flatbuffers", "ros", "thrift", "wire"];

/// One generated file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutFile {
    /// The path below the output directory, with forward slashes.
    pub name: String,
    /// The text.
    pub content: String,
}

/// What a target run gives back to the shell.
#[derive(Clone, Debug, Default)]
pub struct Rendered {
    /// The files, in the order the target wrote them.
    pub files: Vec<OutFile>,
    /// The ledger to write: the old one with the slots of this run. None writes nothing.
    pub lock: Option<Lock>,
    /// The diagnostics of the graph and of the target, in their sorted order.
    pub diags: Vec<Diagnostic>,
}

/// Builds the message graph from the request and renders the target of
/// `params`. The severity policy and the old ledger come already read: an error
/// in either was the shell's to report. An error here is an error of generation,
/// which the response carries. For now no target exists.
pub fn build_and_render(
    _g: &Gen,
    params: &Params,
    _strict: &Strictness,
    _prior: Lock,
) -> Result<Rendered, String> {
    Err(format!("target {} is not implemented yet", params.target))
}
