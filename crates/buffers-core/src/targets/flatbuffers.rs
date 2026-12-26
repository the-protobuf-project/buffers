//! The FlatBuffers target: renders the message graph as one `.fbs` per generated
//! proto file, plus a prelude file when a well-known type was substituted.
//!
//! Three things in FlatBuffers have no proto equivalent, and each is decided
//! here rather than left to flatc:
//!
//! - Slots. Every table field carries an explicit `id:` derived from the neutral
//!   ordinal ([`plan`] owns the derivation, including the two-slot pair a union
//!   consumes).
//! - Layout. A message is a `table` unless it asked to be a `struct`.
//! - Substitution. Maps, oneofs and the well-known types are replaced with a
//!   vector of keyed entry tables, a union with a wrapper table per non-table
//!   arm, and the prelude records.

mod enums;
mod footer;
/// The plan of ids: which slot each field, union and placeholder takes.
pub mod plan;
mod prelude;
mod qualify;
mod record;
mod run;
mod select;
mod types;
mod union;

use super::{Answer, Output, Rendered, Request};
use crate::diag::go_quote;
use run::Run;
use select::fbs_path;

/// The language that every target supports: emit the schema, compile nothing.
pub const SCHEMA_ONLY: &str = "schema";

/// What flatc can compile the emitted schema into, after the schema-only
/// language that comes first. The plugin itself always renders schema.
pub const LANGUAGES: [&str; 16] = [
    SCHEMA_ONLY,
    "cpp",
    "csharp",
    "dart",
    "go",
    "java",
    "kotlin",
    "kotlin-kmp",
    "lobster",
    "lua",
    "nim",
    "php",
    "python",
    "rust",
    "swift",
    "ts",
];

/// The languages that another tool makes from the emitted schema: flatc has no C
/// generator, so `c` is compiled by flatcc. The schema is the same bytes as for
/// no language; the plugin itself starts no tool. They are not in [`LANGUAGES`],
/// whose list is what the refusal below says flatc supports.
pub const OTHER_TOOL_LANGUAGES: [&str; 1] = ["c"];

/// Renders one `.fbs` per generate-flagged proto file that has something to
/// emit, then the prelude when anything reached for a substituted type. The
/// diagnostics of the answer are those the projection found.
pub fn render(req: &Request<'_>) -> Rendered {
    let lang = req.lang;
    if !lang.is_empty() && !LANGUAGES.contains(&lang) && !OTHER_TOOL_LANGUAGES.contains(&lang) {
        return Err(format!(
            "flatbuffers cannot emit {}; flatc supports: {}",
            go_quote(lang),
            LANGUAGES[1..].join(", ")
        ));
    }
    let mut run = Run::new(req);
    let mut files = Vec::new();
    for file in &req.schema.files {
        if let Some(content) = run.file(file) {
            files.push(Output {
                path: fbs_path(&file.path),
                content,
            });
        }
    }
    if let Some(content) = run.prelude() {
        files.push(Output {
            path: prelude::PRELUDE_PATH.to_string(),
            content,
        });
    }
    Ok(Answer {
        files,
        diags: run.diags,
    })
}
