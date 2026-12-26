//! The seam of the kit: the one place where the graph and a target are called.
//!
//! It has the names and shapes of the plugin's `seam.rs`, which the plugin's
//! shell calls, and does what that file is for: builds the graph of the run
//! from its parameters, renders the target the parameters name, and hands the
//! files, the ledger and the diagnostics (the graph's, then the target's) back.

use crate::params::Params;
use buffers_core::diag::{Diagnostic, Strictness};
use buffers_core::graph::{Options, build};
use buffers_core::ledger::Lock;
use buffers_core::provenance::Info;
use buffers_core::targets::{Request, Target};
use kiln_abi::plugin::Gen;
use std::cell::Cell;

/// The target names, in the order the plugin lists them.
pub const TARGET_NAMES: [&str; 5] = ["capnp", "flatbuffers", "ros", "thrift", "wire"];

/// One generated file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutFile {
    /// The path below the output directory, with forward slashes.
    pub name: String,
    /// The text.
    pub content: String,
}

/// What a target run gives back to the shell.
#[derive(Clone, Debug, Default)]
pub struct Rendered {
    /// The files, in the order the target wrote them.
    pub files: Vec<OutFile>,
    /// The ledger to write.
    pub lock: Option<Lock>,
    /// The diagnostics of the graph, then those of the target.
    pub diags: Vec<Diagnostic>,
}

thread_local! {
    /// Whether the target was asked to render since the last [`take_rendered`].
    static RENDERED: Cell<bool> = const { Cell::new(false) };
}

/// Says whether a target rendered on this thread since the last call, and
/// forgets it: a run the shell refused earlier never gets there.
pub fn take_rendered() -> bool {
    RENDERED.replace(false)
}

/// Builds the graph from the request and renders the target of `params`.
pub fn build_and_render(
    g: &Gen,
    params: &Params,
    _strict: &Strictness,
    _prior: Lock,
) -> Result<Rendered, String> {
    let schema = build(
        g,
        &Options {
            strict: params.strict.clone(),
            lock_path: params.lock.clone(),
        },
    )?;
    let target = Target::from_name(&params.target)
        .ok_or_else(|| format!("unknown target {}", params.target))?;
    let info = Info {
        version: "dev".into(),
        ..Info::default()
    };
    let req = Request {
        schema: &schema,
        info: &info,
        languages: &params.languages,
        go_module: &params.go_module,
        lang: "",
    };
    RENDERED.set(true);
    let answer = target.render(&req)?;
    let mut diags = schema.diags.clone();
    diags.extend(answer.diags);
    Ok(Rendered {
        files: answer
            .files
            .into_iter()
            .map(|o| OutFile {
                name: o.path,
                content: o.content,
            })
            .collect(),
        lock: Some(schema.lock),
        diags,
    })
}
