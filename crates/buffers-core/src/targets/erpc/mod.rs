//! The eRPC target: services and their messages in the IDL of eRPC, the remote
//! procedure call library for microcontrollers (github.com/EmbeddedRPC/erpc).
//!
//! `erpcgen` reads the file and writes the client and the server in C, Python or
//! Java. One file is written for a run, `services.erpc`, with every service in it:
//! an eRPC link has one space of service ids, and one program declares a type that
//! two services share once, where two would declare it twice.
//!
//! eRPC writes the fields of a struct one after the other with no number, so both
//! ends must be built from the same file. The one-byte id of a service comes from
//! `(buffers.v1.service).erpc_id` and that of a method from its slot in the ledger.
//!
//! What eRPC cannot carry is left out with a warning (a streaming method) or stops
//! the run (a message that holds itself, an id that is missing or used twice). The
//! mapping is written down, field kind by field kind, in docs/languages.md.

mod decl;
mod fields;
mod member;
mod names;
mod reach;
mod services;

use super::{Answer, Output, Rendered, Request};
use crate::diag::{Diagnostic, Rule, go_quote};
use crate::emit::Buf;
use crate::graph::{Schema, allows as admits};
use crate::provenance::{self, Comment};
use names::Names;

/// The language every target supports: emit the schema, compile nothing.
const SCHEMA_ONLY: &str = "schema";

/// What erpcgen writes.
const LANGUAGES: [&str; 3] = ["c", "python", "java"];

/// The name of the eRPC program, which starts the name of every generated file.
const PROGRAM: &str = "services";

/// One render call's state.
struct Run<'a> {
    /// The graph being rendered.
    schema: &'a Schema,
    /// The names already used in the file.
    names: Names,
    /// The problems found while rendering.
    diags: Vec<Diagnostic>,
}

/// Whether a target allow-list admits eRPC; an empty list admits everything.
fn allows(list: &[String]) -> bool {
    admits(list, "erpc")
}

impl Run<'_> {
    /// Adds a warning of the target.
    fn warn(&mut self, node: &str, message: String, hint: &str) {
        self.diags.push(Diagnostic {
            rule: Rule::Target,
            node: node.to_string(),
            message,
            hint: hint.to_string(),
        });
    }
}

/// Renders the services of the graph as one eRPC program. A graph with no service
/// for eRPC gives no file.
pub fn render(req: &Request<'_>) -> Rendered {
    if !matches!(req.lang, "" | SCHEMA_ONLY) && !LANGUAGES.contains(&req.lang) {
        return Err(format!(
            "erpc cannot emit {}; supported: {}",
            go_quote(req.lang),
            LANGUAGES.join(", ")
        ));
    }
    let mut run = Run {
        schema: req.schema,
        names: Names::default(),
        diags: Vec::new(),
    };
    let services = run.services()?;
    let mut files = Vec::new();
    if services.is_empty() {
        let node = run.schema.files.first().map_or("", |f| f.path.as_str());
        let text = "no service is sent to eRPC, so no file is written";
        run.warn(
            node,
            text.into(),
            "eRPC carries calls: give a service an erpc_id in its buffers.v1.service option",
        );
    } else {
        let mut info = req.info.clone();
        info.target = "erpc".into();
        info.no_ledger = true;
        info.source = run.sources(&services);
        info.notes.push(
            "fields are sent in this order with no number: build both ends from the same file"
                .into(),
        );
        let mut b = Buf::new();
        b.raw(&provenance::render(Comment::Slash, &info));
        b.line("");
        b.line("");
        b.line(&format!("program {PROGRAM}"));
        run.types(&mut b, &services)?;
        run.interfaces(&mut b, &services)?;
        files.push(Output {
            path: format!("{PROGRAM}.erpc"),
            content: b.as_str().to_string(),
        });
    }
    Ok(Answer {
        files,
        diags: run.diags,
    })
}
