//! The ROS 2 target: the message graph as interface definitions, `.msg` for
//! messages, enums and map entries, `.srv` for calls, and a topic manifest for
//! publications. Port of Go `plugin/factory/target/ros`.
//!
//! ROS has no enums, unions, maps, optionals or nested types, so each of those
//! is rewritten: an enum is a message of typed constants and a `value` field, a
//! oneof is a discriminant constant block plus every arm as an ordinary field
//! (reported, because it is lossy), a map is an array of two-field entry
//! messages, and a nested type is its own file. What ROS has that no other
//! target here has is a bound as part of the type, `float64[<=64]`, which is what
//! `max_len` is for.

mod msg;
/// Proto names mapped onto ROS ones.
pub mod names;
mod select;
mod srv;
mod types;

use super::{Answer, Output, Rendered, Request};
use crate::diag::{Diagnostic, go_quote};
use crate::graph::Schema;
use crate::provenance::Info;

/// The language every target supports: emit the IDL, compile nothing.
const SCHEMA_ONLY: &str = "schema";

/// What `rosidl` generates from the emitted definitions; the first entry is the
/// IDL itself.
const LANGUAGES: [&str; 4] = [SCHEMA_ONLY, "c", "cpp", "python"];

/// One publication, recorded for the manifest.
struct Topic {
    /// The topic a subscriber listens on.
    name: String,
    /// The ROS message carried on it.
    type_name: String,
    /// The proto service the topic was derived from.
    service: String,
    /// The streaming method that publishes it.
    method: String,
    /// That method's first doc line.
    doc: String,
}

/// One render call's mutable state.
struct Run<'a> {
    /// The graph being rendered.
    schema: &'a Schema,
    /// The provenance stamped into every banner, with the target set.
    info: Info,
    /// The files written so far, in order.
    files: Vec<Output>,
    /// The publications, for the manifest.
    topics: Vec<Topic>,
    /// The problems found while projecting types.
    diags: Vec<Diagnostic>,
}

impl Run<'_> {
    /// Hands a finished file to the output.
    fn sink(&mut self, path: String, content: String) {
        self.files.push(Output { path, content });
    }

    /// Records a diagnostic, ignoring none so callers can pass a projection's
    /// result directly.
    fn collect(&mut self, d: Option<Diagnostic>) {
        self.diags.extend(d);
    }
}

/// Renders the graph as ROS 2 interface files.
pub fn render(req: &Request<'_>) -> Rendered {
    let lang = req.lang;
    if !lang.is_empty() && lang != SCHEMA_ONLY && !LANGUAGES.contains(&lang) {
        return Err(format!(
            "ros cannot emit {}; rosidl produces: {}",
            go_quote(lang),
            LANGUAGES[1..].join(", ")
        ));
    }
    let mut info = req.info.clone();
    info.target = "ros".into();
    let mut run = Run {
        schema: req.schema,
        info,
        files: Vec::new(),
        topics: Vec::new(),
        diags: Vec::new(),
    };
    for file in &req.schema.files {
        run.file(file);
    }
    run.manifest();
    Ok(Answer {
        files: run.files,
        diags: run.diags,
    })
}
