//! The Thrift target: Apache Thrift IDL, one `.thrift` per generated proto file
//! and a service per proto service.
//!
//! Thrift numbers fields the way proto does, so the field number is emitted
//! verbatim and the ledger has no authority over this target. Identifiers are
//! left alone except for the words the compiler claims and for nesting, which
//! Thrift does not have. What it cannot hold is reported, not done quietly: no
//! unsigned integers, no 32-bit float, no streaming, no dynamically typed JSON.

/// Collisions of flattened names.
mod collide;
/// Documentation as a Thrift doc comment.
pub mod docs;
/// Enums.
mod enums;
/// The Thrift field id ceiling.
pub mod fieldid;
/// Includes of imported files.
mod includes;
/// The generators thrift can produce.
pub mod langs;
/// Identifiers and type names.
pub mod names;
/// The records standing in for well-known types.
mod prelude;
/// References to types.
mod qualify;
/// The state of one render and the rendering of a file.
mod run;
/// What is emitted and where.
mod select;
/// Services.
mod service;
/// Messages as structs.
pub mod structs;
/// Type projection.
pub mod types;
/// Oneofs as unions.
mod union;

use super::{Answer, Output, Rendered, Request};
use crate::diag::go_quote;
use langs::{SCHEMA_ONLY, languages, supports};
use prelude::PRELUDE_PATH;
use run::Run;
use select::thrift_path;

/// Renders the graph as Thrift files: one `.thrift` per generated proto file
/// that has something to emit, then the prelude when a substituted well-known
/// type was reached for. The diagnostics of the run are the answer's.
pub fn render(req: &Request<'_>) -> Rendered {
    let lang = req.lang;
    if !lang.is_empty() && lang != SCHEMA_ONLY && !supports(lang) {
        return Err(format!(
            "thrift cannot emit {}; supported: {}",
            go_quote(lang),
            languages()[1..].join(", ")
        ));
    }
    let mut info = req.info.clone();
    info.target = "thrift".to_string();
    let mut run = Run::new(req.schema, info);
    let mut files = Vec::new();
    for file in &req.schema.files {
        if let Some(content) = run.file(file) {
            files.push(Output {
                path: thrift_path(&file.path),
                content,
            });
        }
    }
    if let Some(content) = run.prelude() {
        files.push(Output {
            path: PRELUDE_PATH.to_string(),
            content,
        });
    }
    Ok(Answer {
        files,
        diags: run.diags,
    })
}
