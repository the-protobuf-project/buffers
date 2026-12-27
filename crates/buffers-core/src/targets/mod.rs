//! The targets: FlatBuffers, Cap'n Proto, Thrift, ROS 2, Wire and nanopb.
//!
//! Each target is one module with one entry, `render`, from a [`Request`] to an
//! [`Answer`] or an error. Every module starts as a single file that answers
//! "not implemented"; a target is filled by replacing `NAME.rs` with a directory
//! `NAME/mod.rs` that keeps the same public `render`, so this file is never
//! touched when a target is written.
//!
//! What a Go target does, and where it shows here:
//!
//! - `New(sink, info, ...)` takes the provenance and, for Cap'n Proto, the Go
//!   module and the languages of the run: they are fields of the [`Request`].
//! - `Generate(ctx, model, lang)` takes the graph and a language, which the
//!   plugin leaves empty and the `buffers` command sets: also fields.
//! - The sink receives each file as the target writes it: the [`Answer`] holds
//!   the files in that order, duplicates and all.
//! - A target adds its diagnostics to the graph's list after the graph's own
//!   (`m.Schema.Diags = append(...)`), and only when it succeeds: they are
//!   [`Answer::diags`], for the caller to put after those of the graph.
//! - An error from `Generate` is the `Err` text; the files written before it
//!   are lost, as protogen drops them from a response that carries an error.

use crate::diag::Diagnostic;
use crate::graph::Schema;
use crate::provenance::Info;

/// Cap'n Proto.
pub mod capnp;
/// FlatBuffers.
pub mod flatbuffers;
/// Options for nanopb, the C library for microcontrollers.
pub mod nanopb;
/// ROS 2 interface definitions.
pub mod ros;
/// Thrift.
pub mod thrift;
/// Square Wire.
pub mod wire;

/// What a target renders from: everything the Go registry hands the targets.
#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    /// The message graph of the run, with the ledger it recorded and the
    /// diagnostics of the graph.
    pub schema: &'a Schema,
    /// What the banner of every file says: the plugin version and the protoc
    /// version. The target sets `target` and `source` itself, as Go's `New` does.
    pub info: &'a Info,
    /// The languages the run will ultimately produce, across every target: one
    /// entry for each `lang=` parameter, in order. Empty when there is none.
    pub languages: &'a [String],
    /// The Go module that generated Cap'n Proto code will live in, from
    /// `go_module=`. Empty when none was given.
    pub go_module: &'a str,
    /// The language to render for: the third argument of Go's `Generate`. The
    /// plugin always gives it empty.
    pub lang: &'a str,
}

/// One file a target writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    /// The path relative to the output directory, with forward slashes.
    pub path: String,
    /// The content.
    pub content: String,
}

/// What a target answers when it succeeds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    /// The files, in the order the target wrote them. The same path may come
    /// twice: the Go sink does not refuse it, and protoc does.
    pub files: Vec<Output>,
    /// The diagnostics the target adds, in the order it found them. The caller
    /// puts them after those of the graph and applies the `strict=` policy to
    /// the whole list.
    pub diags: Vec<Diagnostic>,
}

/// What a target answers: its files and diagnostics, or the text of the error
/// that failed the run.
pub type Rendered = Result<Answer, String>;

/// The targets.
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
    /// nanopb.
    Nanopb,
}

impl Target {
    /// Every target, in the order of this enum.
    pub const ALL: [Target; 6] = [
        Target::Flatbuffers,
        Target::Capnp,
        Target::Thrift,
        Target::Ros,
        Target::Wire,
        Target::Nanopb,
    ];

    /// The name of the target as the `target=` parameter spells it.
    pub fn name(self) -> &'static str {
        match self {
            Target::Flatbuffers => "flatbuffers",
            Target::Capnp => "capnp",
            Target::Thrift => "thrift",
            Target::Ros => "ros",
            Target::Wire => "wire",
            Target::Nanopb => "nanopb",
        }
    }

    /// The target with this name, spelled exactly (lower case), or None.
    pub fn from_name(name: &str) -> Option<Target> {
        Target::ALL.into_iter().find(|t| t.name() == name)
    }

    /// The names the plugin offers for an unknown or missing target: sorted and
    /// joined with a comma and a space, as the Go registry's `TargetNames` does.
    ///
    /// It is the recorded text of v0.2.4, which testdata/_baseline holds, so it does
    /// not name nanopb. Naming it changes twelve recorded runs, which is a decision
    /// for a maintainer (docs/languages.md, "nanopb").
    pub fn names_text() -> String {
        let mut names: Vec<&str> = Target::ALL
            .iter()
            .filter(|t| **t != Target::Nanopb)
            .map(|t| t.name())
            .collect();
        names.sort_unstable();
        names.join(", ")
    }

    /// Renders the request through this target.
    pub fn render(self, req: &Request<'_>) -> Rendered {
        match self {
            Target::Flatbuffers => flatbuffers::render(req),
            Target::Capnp => capnp::render(req),
            Target::Thrift => thrift::render(req),
            Target::Ros => ros::render(req),
            Target::Wire => wire::render(req),
            Target::Nanopb => nanopb::render(req),
        }
    }
}

/// The answer of a target that is not written yet.
pub fn not_implemented(target: &str) -> String {
    format!("the {target} target is not implemented")
}
