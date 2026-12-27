//! Loads, compiles and builds the model: the steps that a command and the
//! plugin's seam both take to get from the config's protos to the message graph.

use super::descset::read_plan;
use super::edition;
use super::errors::describe;
use super::inputs::{Input, SourcePlan, plan_source};
use super::kiln::{self, Job};
use super::request::{Order, arrange};
use super::respell::{self, Changes};
use super::sourcejob::{Prepared, source_job};
use super::twin::Twin;
use buffers_core::gopkg::{self, Rules};
use buffers_core::graph::{self, Options, Schema};
use buffers_core::openenum;
use kiln_abi::plugin::{Gen, Options as Serve};
use std::cell::RefCell;
use std::path::Path;

/// What kiln is to compile, and what the request is rewritten to.
struct Plan {
    job: Job,
    generate: Vec<String>,
    given: Option<Vec<String>>,
    source: SourcePlan,
    /// Names kiln gives files and the names the config spelled for them.
    rename: Vec<(String, String)>,
    /// Files only kiln needs, to be left out of the request.
    drop: Vec<String>,
    /// A file to generate that a descriptor set lacks.
    missing: Option<String>,
    /// Two spellings of one file to generate.
    twin: Option<Twin>,
}

/// Reads the input the config names: a descriptor set, or the protos on disk.
fn plan(input: &Input, dir: &Path) -> Result<Plan, String> {
    if input.descriptor_set.is_empty() {
        let source = plan_source(input)?;
        if let (true, Some(failed)) = (source.files.is_empty(), &source.pending) {
            return Err(failed.clone());
        }
        let Prepared {
            job,
            rename,
            drop,
            twin,
        } = source_job(&source, dir)?;
        let generate = source.files.iter().map(|(n, _)| n.clone()).collect();
        return Ok(Plan {
            job,
            generate,
            given: None,
            source,
            rename,
            drop,
            missing: None,
            twin,
        });
    }
    let set = read_plan(&input.descriptor_set, &input.generate)?;
    let at = dir.join("set.binpb");
    std::fs::write(&at, &set.bytes).map_err(|e| format!("write {}: {e}", at.display()))?;
    let job = Job {
        roots: Vec::new(),
        inputs: vec![at.to_string_lossy().into_owned()],
    };
    Ok(Plan {
        job,
        generate: set.targets,
        given: Some(set.names),
        source: SourcePlan::default(),
        rename: Vec::new(),
        drop: Vec::new(),
        missing: set.missing,
        twin: None,
    })
}

/// Compiles the input with kiln, started once, and returns the encoded request.
fn compile(plan: &Plan, kiln_at: Option<&Path>, dir: &Path) -> Result<Vec<u8>, String> {
    let kiln_at = match kiln_at {
        Some(p) => p.to_path_buf(),
        None => kiln::locate()?,
    };
    kiln::verify(&kiln_at)?;
    let config = dir.join("kiln.yaml");
    std::fs::write(&config, "").map_err(|e| format!("write {}: {e}", config.display()))?;
    let out = dir.join("request.bin");
    let raw = kiln::compile(&kiln_at, &plan.job, &config, &out).map_err(|mut f| {
        if let Some(twin) = &plan.twin {
            f.said = twin.respell(&f.said);
        }
        describe(&f, &plan.source.roots, &|name| read(&plan.source, name))
    })?;
    let changes = Changes {
        rename: &plan.rename,
        drop: &plan.drop,
    };
    let raw = respell::apply(&raw, &changes).map_err(|e| format!("build plugin request: {e}"))?;
    let order = plan.given.as_deref().map_or(Order::Imports, Order::Given);
    arrange(&raw, &plan.generate, order).map_err(|e| format!("build plugin request: {e}"))
}

/// The text of the proto `name`, found under the import roots.
fn read(source: &SourcePlan, name: &str) -> Option<String> {
    std::fs::read_to_string(source.resolve(name)?).ok()
}

/// Refuses the request as protogen does: the files it has first, by their
/// import paths, and only then a file to generate that it lacks. A descriptor
/// set is looked at from the files to generate and what they import.
fn refuse(g: &Gen, plan: &Plan) -> Result<(), String> {
    let lacks = plan
        .missing
        .as_ref()
        .map(|t| format!("build plugin request: no descriptor for generated file: {t}"));
    if let (true, Some(e)) = (g.files_to_generate().is_empty(), &lacks) {
        return Err(e.clone());
    }
    let rules = if plan.given.is_none() {
        Rules::COMMAND
    } else {
        Rules::PLUGIN
    };
    gopkg::check(g, &[], rules).map_err(|e| format!("build plugin request: {e}"))?;
    openenum::check(g, rules.scope).map_err(|e| format!("build plugin request: {e}"))?;
    lacks.map_or(Ok(()), Err)
}

/// Compiles the protos or the descriptor set the config names and builds the
/// message graph from them, reading the committed ledger as it goes. `kiln_at`
/// is the kiln to run, or None to look for one.
pub fn schema(input: &Input, opts: &Options, kiln_at: Option<&Path>) -> Result<Schema, String> {
    built(input, opts, kiln_at).map(|(schema, _)| schema)
}

/// Does what [`schema`] does, and returns the encoded request beside the graph,
/// for a target whose compiler reads the descriptors.
pub fn built(
    input: &Input,
    opts: &Options,
    kiln_at: Option<&Path>,
) -> Result<(Schema, Vec<u8>), String> {
    let dir = tempfile::tempdir().map_err(|e| format!("create temporary directory: {e}"))?;
    let plan = plan(input, dir.path())?;
    let request = compile(&plan, kiln_at, dir.path())?;
    if let Some(failed) = &plan.source.pending {
        return Err(failed.clone());
    }
    let built = RefCell::new(None);
    let from_source = plan.given.is_none();
    Serve::default()
        .serve(request.as_slice(), std::io::sink(), |g| {
            let checked = if from_source {
                edition::check(g, &|n| read(&plan.source, n))
            } else {
                Ok(())
            };
            let made = checked
                .and_then(|()| refuse(g, &plan))
                .and_then(|()| graph::build(g, opts));
            built.replace(Some(made));
            Ok(())
        })
        .map_err(|e| format!("build plugin request: {e}"))?;
    let made = built
        .take()
        .unwrap_or_else(|| Err("the request was not read".to_string()))?;
    Ok((made, request))
}
