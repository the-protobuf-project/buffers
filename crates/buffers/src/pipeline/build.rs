//! Loads, compiles and builds the model: the steps that a command and the
//! plugin's seam both take to get from the config's protos to the message graph.

use super::descset::read_set;
use super::edition;
use super::errors::describe;
use super::inputs::{Input, SourcePlan, plan_source};
use super::kiln::{self, Job};
use super::request::{Order, arrange};
use buffers_core::graph::{self, Options, Schema};
use kiln_abi::plugin::Options as Serve;
use std::cell::RefCell;
use std::path::Path;

/// What kiln is to compile, and what the request is rewritten to.
struct Plan {
    job: Job,
    generate: Vec<String>,
    given: Option<Vec<String>>,
    source: SourcePlan,
}

/// Reads the input the config names: a descriptor set, or the protos on disk.
fn plan(input: &Input, dir: &Path) -> Result<Plan, String> {
    if input.descriptor_set.is_empty() {
        let source = plan_source(input)?;
        if let (true, Some(failed)) = (source.files.is_empty(), &source.pending) {
            return Err(failed.clone());
        }
        let job = Job {
            roots: source.roots.clone(),
            inputs: source.files.iter().map(|(_, disk)| disk.clone()).collect(),
        };
        let generate = source.files.iter().map(|(n, _)| n.clone()).collect();
        return Ok(Plan {
            job,
            generate,
            given: None,
            source,
        });
    }
    let set = read_set(&input.descriptor_set, &input.generate)?;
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
    let raw = kiln::compile(&kiln_at, &plan.job, &config, &out)
        .map_err(|f| describe(&f, &plan.source.roots, &|name| read(&plan.source, name)))?;
    let order = plan.given.as_deref().map_or(Order::Imports, Order::Given);
    arrange(&raw, &plan.generate, order).map_err(|e| format!("build plugin request: {e}"))
}

/// The text of the proto `name`, found under the import roots.
fn read(source: &SourcePlan, name: &str) -> Option<String> {
    std::fs::read_to_string(source.resolve(name)?).ok()
}

/// Compiles the protos or the descriptor set the config names and builds the
/// message graph from them, reading the committed ledger as it goes. `kiln_at`
/// is the kiln to run, or None to look for one.
pub fn schema(input: &Input, opts: &Options, kiln_at: Option<&Path>) -> Result<Schema, String> {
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
            let made = if from_source {
                edition::check(g, &|n| read(&plan.source, n)).and_then(|()| graph::build(g, opts))
            } else {
                graph::build(g, opts)
            };
            built.replace(Some(made));
            Ok(())
        })
        .map_err(|e| format!("build plugin request: {e}"))?;
    built
        .take()
        .unwrap_or_else(|| Err("the request was not read".to_string()))
}
