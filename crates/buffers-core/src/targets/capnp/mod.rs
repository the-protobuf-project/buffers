//! The Cap'n Proto target: renders the message graph as `.capnp` schema,
//! including RPC interfaces derived from the services.
//!
//! What the target decides, as in the Go package:
//!
//! - Identifiers: Cap'n Proto needs a lowercase initial on members and an
//!   uppercase one on types, so every proto name is rewritten (see [`names`]).
//! - Identity: every file, struct, enum and interface carries an explicit
//!   64-bit id, so regenerating an unchanged proto gives identical bytes.
//! - Ordinals: a struct's ordinals must run 0..N-1 with no gap; the target
//!   checks it before emitting, because the message naming the struct is more
//!   useful than the one naming a line of the output.
//! - Streaming: a server-streaming method becomes a call taking a generated
//!   sink interface, as Cap'n Proto RPC has no streaming return.

mod annotations;
mod annotations_emit;
mod iface;
mod imports;
/// The identifier rules: members, types and enumerants.
pub mod names;
mod prelude;
mod qualify;
mod run;
mod select;
mod structs;
mod types;
mod union;

use super::{Answer, Output, Rendered, Request};
use crate::diag::go_quote;
pub use annotations::{annotation_languages, needs_annotations};
use run::Run;
use select::capnp_path;

/// What `capnp compile` can produce from the emitted schema, in the order the
/// Go target lists it. The first entry is the language every target supports:
/// emit the IDL, compile nothing.
pub const LANGUAGES: [&str; 10] = [
    "schema", "c++", "cpp", "go", "rust", "java", "kotlin", "python", "ts", "csharp",
];

/// The language every target supports: emit the IDL, compile nothing.
const SCHEMA_ONLY: &str = "schema";

/// Renders one `.capnp` per generate-flagged proto file, then the prelude when
/// a file needed it. A language the target cannot emit is the error.
pub fn render(req: &Request<'_>) -> Rendered {
    let lang = req.lang;
    if !lang.is_empty() && lang != SCHEMA_ONLY && !LANGUAGES.contains(&lang) {
        return Err(format!(
            "capnp cannot emit {}; supported: {}",
            go_quote(lang),
            LANGUAGES[1..].join(", ")
        ));
    }
    let mut r = Run::new(req);
    let mut files = Vec::new();
    for file in &req.schema.files {
        if let Some(content) = r.file(file) {
            files.push(Output {
                path: capnp_path(&file.path),
                content,
            });
        }
    }
    if let Some(content) = r.prelude() {
        files.push(Output {
            path: prelude::PRELUDE_PATH.to_string(),
            content,
        });
    }
    Ok(Answer {
        files,
        diags: r.diags,
    })
}
