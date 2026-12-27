//! One run of the plugin, from the parameters to the response.

use crate::gopkg;
use crate::output;
use crate::params::{self, Params};
use crate::seam::{self, TARGET_NAMES};
use buffers_core::diag::{go_quote, parse_strict};
use buffers_core::gopkg::Scope;
use buffers_core::ledger::{guard, load_lock};
use buffers_core::openenum;
use buffers_core::targets::Target;
use kiln_abi::plugin::Gen;
use std::io::Write;

/// How a run fails.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// Nothing can be answered: the text goes to stderr and the exit status
    /// is 1. The parameters and the Go import path rules fail this way.
    Fatal(String),
    /// The run failed in generation: the text is the error of the response,
    /// which protoc, buf and kiln show, and the exit status is 0.
    Generation(String),
}

/// The target names as the messages list them.
fn target_names() -> String {
    TARGET_NAMES.join(", ")
}

/// Checks the target the parameters name.
fn check_target(p: &Params) -> Result<(), Failure> {
    if Target::from_name(&p.target).is_some() {
        return Ok(());
    }
    Err(Failure::Generation(if p.target.is_empty() {
        format!(
            "required option \"target\" is missing — add opt: [target={}] to your buf.gen.yaml plugin entry",
            target_names()
        )
    } else {
        format!(
            "unknown target {} — valid targets: {}",
            go_quote(&p.target),
            target_names()
        )
    }))
}

/// Runs the plugin on one request. Warnings go to stderr as they are meant to;
/// the files go to the response.
pub fn generate(g: &Gen, stderr: &mut dyn Write) -> Result<(), Failure> {
    let (params, protogen) = params::parse(g.param()).map_err(Failure::Fatal)?;
    gopkg::check(g, &protogen.mappings).map_err(Failure::Fatal)?;
    openenum::check(g, Scope::Imports).map_err(Failure::Fatal)?;
    check_target(&params)?;
    let strict = parse_strict(&params.strict).map_err(Failure::Generation)?;
    // The slow part, a run of kiln under protoc and buf, comes before the turn.
    // It is kept for the build, which reports its error.
    let _ = g.ir();
    // Held until the ledger is written: another run must not read it in between.
    let _turn = guard(&params.lock);
    let prior = load_lock(&params.lock).map_err(Failure::Generation)?;
    let rendered =
        seam::build_and_render(g, &params, &strict, prior).map_err(Failure::Generation)?;
    let files =
        output::finish(rendered, &params, &protogen.module, stderr).map_err(Failure::Generation)?;
    for f in files {
        g.write(f.name, f.content);
    }
    Ok(())
}
