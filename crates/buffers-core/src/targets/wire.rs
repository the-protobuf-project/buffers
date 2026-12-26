//! The Square Wire target: build wiring for the JVM protobuf implementation.
//! Port of Go `plugin/factory/target/wire`.
//!
//! Every other target converts: proto in, a different IDL out. Wire is not a
//! different IDL. It consumes .proto directly, so the schema this target would
//! emit is the schema the user already has, and copying it would only create a
//! second copy to drift. What Wire needs from a build, and nothing in a .proto
//! supplies, is the wiring: which types are roots for tree shaking, what RPC
//! role the generated code plays, and where the sources are.
//!
//! AIP makes the choice of roots mechanical: an API's roots are its services and
//! its resources, which is derivable from `google.api.resource` and the service
//! declarations.
//!
//! What it emits:
//!
//! - `wire.gradle.kts`, the `wire { }` block, roots derived from AIP;
//! - `Topics.kt`, topic constants for streaming methods, when any exist.

mod gradle;
mod roots;
mod select;
mod topics;

use super::{Answer, Output, Rendered, Request};
use crate::diag::{Diagnostic, go_quote};
use crate::graph::Schema;
use crate::provenance::Info;

/// The language every target supports: emit the IDL, compile nothing.
const SCHEMA_ONLY: &str = "schema";

/// The language the Gradle block is written for when the caller did not choose:
/// Kotlin is Wire's primary backend and the one its RPC support targets.
const DEFAULT_LANGUAGE: &str = "kotlin";

/// What the Wire compiler generates from the rooted schema; the first entry is
/// the schema itself.
const LANGUAGES: [&str; 4] = [SCHEMA_ONLY, "kotlin", "java", "swift"];

/// One render call's state.
struct Run<'a> {
    /// The graph being rendered.
    schema: &'a Schema,
    /// The provenance stamped into every banner, with the target set.
    info: Info,
    /// The language the build block is written for.
    lang: &'a str,
    /// The files written so far, in order.
    files: Vec<Output>,
    /// The problems found while rendering.
    diags: Vec<Diagnostic>,
}

impl Run<'_> {
    /// Hands a finished file to the output.
    fn sink(&mut self, path: String, content: String) {
        self.files.push(Output { path, content });
    }
}

/// Renders the graph as Square Wire build wiring.
pub fn render(req: &Request<'_>) -> Rendered {
    let lang = match req.lang {
        "" | SCHEMA_ONLY => DEFAULT_LANGUAGE,
        other => other,
    };
    if !LANGUAGES.contains(&lang) {
        return Err(format!(
            "wire cannot emit {}; supported: {}",
            go_quote(lang),
            LANGUAGES[1..].join(", ")
        ));
    }
    let mut info = req.info.clone();
    info.target = "wire".into();
    let mut run = Run {
        schema: req.schema,
        info,
        lang,
        files: Vec::new(),
        diags: Vec::new(),
    };
    run.gradle();
    run.topics();
    Ok(Answer {
        files: run.files,
        diags: run.diags,
    })
}
