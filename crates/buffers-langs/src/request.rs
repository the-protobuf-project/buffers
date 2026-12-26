//! The two types a compile is made of: what to compile, and with what.

use crate::error::Error;
use crate::install::Install;

/// One compile: a target's emitted schema, in one language.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Request {
    /// The buffers target whose schema is being compiled.
    pub target: String,
    /// The language to produce.
    pub language: String,
    /// The directory the schema was emitted into. It is also the import root,
    /// since the schema's own includes are relative to it.
    pub schema_dir: String,
    /// Where the compiled code goes. Created if absent.
    pub out_dir: String,
    /// The schema files to compile, relative to `schema_dir`.
    pub files: Vec<String>,
    /// Extra generator flags for this invocation: the package-naming options that
    /// vary per group.
    pub flags: Vec<String>,
    /// Generator options for a compiler that takes them attached to the generator
    /// name rather than as separate flags. Thrift spells its Go module root
    /// `--gen go:package_prefix=...`, so the two cannot share `flags`.
    pub options: Vec<String>,
    /// The languages whose annotation blocks the emitted schema carries. A schema
    /// annotated for Go needs go.capnp resolvable even when it is compiled as
    /// C++, because an unresolvable import fails the parse.
    pub annotated: Vec<String>,
}

/// Builds the command line for one request.
pub type ArgsFn = fn(&Request) -> Result<Vec<String>, Error>;

/// An external compiler.
#[derive(Debug, Clone)]
pub struct Tool {
    /// The executable name looked up on PATH.
    pub binary: &'static str,
    /// How to obtain it, resolved to this machine's package manager when printed.
    pub install: Install,
    /// Builds the command line for one request.
    pub args: ArgsFn,
    /// Makes `run` invoke the compiler once per schema file rather than once for
    /// the whole list. It exists for Apache Thrift, which takes one input file.
    pub per_file: bool,
    /// Which line of `--version` output to report, counting from 0. flatcc prints
    /// its banner first and the version on the second line.
    pub version_line: usize,
}
