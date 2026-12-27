//! The nanopb target: the options nanopb reads to give a message a fixed size.
//!
//! nanopb turns a .proto into C for microcontrollers. It needs no other schema
//! language: it reads the .proto itself, and keeps the proto field numbers. What
//! a .proto cannot tell it is how large a string, a bytes or a repeated field may
//! get, and without that nanopb turns the field into a callback. It takes the
//! answer from a `.options` file beside the .proto, which people write by hand.
//! This target writes that file from `(buffers.v1.field).max_len` and
//! `fixed_len`, and says which fields still have no bound. It never invents one.
//!
//! One `.options` file is written for each .proto the C code needs: the files to
//! generate, and the files that declare a type they use, because the C header of
//! one includes the header of the other. An import that only options use, such as
//! `buffers/v1/annotations.proto`, is taken out of the header with `exclude`.
//!
//! Services have no form in nanopb and are left out. The mapping is written down,
//! field kind by field kind, in docs/languages.md; `bounds` holds it in code.

mod bounds;
mod cycles;
mod files;
mod problem;
mod render;

use super::{Answer, Output, Rendered, Request};
use crate::diag::{Diagnostic, go_quote};
use crate::graph::Schema;
use crate::provenance::Info;
use std::collections::BTreeSet;

/// The language every target supports: emit the options, compile nothing.
const SCHEMA_ONLY: &str = "schema";

/// The one language nanopb generates.
const LANGUAGE: &str = "c";

/// One render call's state.
struct Run<'a> {
    /// The graph being rendered.
    schema: &'a Schema,
    /// The provenance stamped into every banner, with the target set.
    info: Info,
    /// The fields that would make a message hold itself, by full name.
    cut: BTreeSet<String>,
    /// The messages of the files to generate and all they hold, by full name. The
    /// others are in a file that is needed for one of its types only.
    reached: BTreeSet<String>,
    /// The files written so far, in order.
    files: Vec<Output>,
    /// The fields nanopb cannot give a fixed size, and what to do about each.
    diags: Vec<Diagnostic>,
}

/// Renders the graph as nanopb option files.
pub fn render(req: &Request<'_>) -> Rendered {
    if !matches!(req.lang, "" | SCHEMA_ONLY | LANGUAGE) {
        return Err(format!(
            "nanopb cannot emit {}; supported: {LANGUAGE}",
            go_quote(req.lang)
        ));
    }
    let mut info = req.info.clone();
    info.target = "nanopb".into();
    // nanopb keeps the proto field numbers, so no line below is a slot.
    info.no_ledger = true;
    let mut run = Run {
        schema: req.schema,
        info,
        cut: BTreeSet::new(),
        reached: BTreeSet::new(),
        files: Vec::new(),
        diags: Vec::new(),
    };
    let needed = run.needed_files();
    run.cut = run.find_cycles(&needed);
    run.reached = run.find_reached();
    for file in needed {
        run.file(file);
    }
    Ok(Answer {
        files: run.files,
        diags: run.diags,
    })
}
