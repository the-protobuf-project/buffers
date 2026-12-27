//! The seam: the one place where the message graph and the targets are called.
//!
//! It does what the Go plugin's `main` does between the flags and the ledger:
//! builds the message graph of the run, picks the target, gives it the banner
//! information, the languages and the Go module, and hands back what it wrote.

use crate::params::Params;
use crate::run::VERSION;
use buffers_core::diag::{Diagnostic, Strictness};
use buffers_core::graph::{Options, build};
use buffers_core::ledger::{Lock, keep_unseen};
use buffers_core::provenance::Info;
use buffers_core::targets::{Request, Target};
use kiln_abi::plugin::Gen;
use std::collections::BTreeSet;

/// The target names, in the order the plugin lists them. The list is the recorded
/// text of v0.2.4 and leaves nanopb out (see `Target::names_text`).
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
    /// The ledger to write: the slots of this run, and those the old one holds
    /// of packages this run does not generate. None writes nothing.
    pub lock: Option<Lock>,
    /// The diagnostics of the graph in their sorted order, then those of the
    /// target in the order it found them.
    pub diags: Vec<Diagnostic>,
}

#[cfg(test)]
thread_local! {
    /// Whether a target was asked to render since the last [`take_rendered`].
    static RENDERED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Says whether a target was asked to render on this thread since the last
/// call, and forgets it. A run that the shell or the graph refused earlier
/// never gets there; the tests ask this to tell such a run from one that did.
/// Only test builds have it, the kit's included.
#[cfg(test)]
pub fn take_rendered() -> bool {
    RENDERED.replace(false)
}

/// The compiler version of the request as the banner shows it, `v1.2.3`, with
/// no suffix; empty when the request names none.
fn protoc_version(g: &Gen) -> String {
    match &g.request().compiler_version {
        Some(v) => format!("v{}.{}.{}", v.major(), v.minor(), v.patch()),
        None => String::new(),
    }
}

/// Builds the message graph from the request and renders the target of
/// `params`. The graph reads the severity policy and the old ledger itself, and
/// stops the run on the schema problems the policy makes errors; the shell has
/// read both already, so a bad spec or ledger was its to report. An error here
/// is an error of generation, which the response carries and which leaves the
/// ledger unwritten. The ledger comes back with the files: writing it is the
/// shell's, and happens whether or not the diagnostics fail the run.
pub fn build_and_render(
    g: &Gen,
    params: &Params,
    _strict: &Strictness,
    prior: Lock,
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
        version: VERSION.into(),
        protoc_version: protoc_version(g),
        ..Info::default()
    };
    let req = Request {
        schema: &schema,
        info: &info,
        languages: &params.languages,
        go_module: &params.go_module,
        lang: "",
    };
    #[cfg(test)]
    RENDERED.set(true);
    let answer = target.render(&req)?;
    let mut diags = schema.diags.clone();
    diags.extend(answer.diags);
    let packages: BTreeSet<String> = schema.files.iter().map(|f| f.package.clone()).collect();
    let known = schema.messages.keys().map(String::as_str);
    let lock = keep_unseen(schema.lock.clone(), &prior, &packages, known);
    Ok(Rendered {
        files: answer
            .files
            .into_iter()
            .map(|o| OutFile {
                name: o.path,
                content: o.content,
            })
            .collect(),
        lock: Some(lock),
        diags,
    })
}
