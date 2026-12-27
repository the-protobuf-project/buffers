//! `buffers generate`: renders every configured target and writes the ledger.

use super::compile::compile;
use super::langtable::{known, valid_targets};
use super::output::{DiskSink, report, write_lock};
use super::select::select_entries;
use crate::config::{self, Config, Entry};
use crate::pipeline::{Pipeline, RenderRequest};
use buffers_core::ledger::guard;
use std::io::Write;

/// The flags of `generate`.
#[derive(Debug, Clone, Default)]
pub struct Args {
    /// `--config`: the path of buffers.yaml.
    pub config: String,
    /// `--target`: render only these targets; empty means every entry.
    pub targets: Vec<String>,
    /// `--lang`: compile into this language, overriding the config's.
    pub lang: String,
    /// `--dry-run`: report what would be written without writing it.
    pub dry_run: bool,
}

/// Loads the config and runs the whole pipeline.
pub fn run<P: Pipeline>(
    pipeline: &P,
    args: &Args,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), String> {
    let cfg = config::load(&args.config).map_err(|e| e.to_string())?;
    generate(pipeline, &cfg, args, out, err)
}

/// Every language an entry will ultimately produce.
fn entry_languages(e: &Entry, over: &str) -> Vec<String> {
    if over.is_empty() {
        e.languages.clone()
    } else {
        vec![over.to_string()]
    }
}

/// The language a target renders for. Only the Wire target's output depends on
/// it; the others emit one schema whatever the compiler does with it later.
fn render_language(e: &Entry, over: &str) -> String {
    match (over.is_empty(), e.languages.first()) {
        (false, _) => over.to_string(),
        (true, Some(first)) => first.clone(),
        (true, None) => String::new(),
    }
}

/// Runs the pipeline over the selected entries, then the ledger, the report and
/// the compilers.
fn generate<P: Pipeline>(
    pipeline: &P,
    cfg: &Config,
    args: &Args,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), String> {
    let entries = select_entries(cfg, &args.targets)?;
    // This run's turn on the ledger, from reading it to writing it. A dry run
    // writes nothing and waits for nobody.
    let turn = (!args.dry_run).then(|| guard(&cfg.lock));
    let model = pipeline.build(cfg)?;
    let mut written = 0;
    for e in &entries {
        let dir = cfg.out_dir(e);
        let mut sink = DiskSink::new(&dir, args.dry_run, out);
        if !known(&e.target) {
            return Err(format!(
                "unknown target \"{}\" — valid targets: {}",
                e.target,
                valid_targets()
            ));
        }
        let req = RenderRequest {
            entry: e,
            languages: entry_languages(e, &args.lang),
            language: render_language(e, &args.lang),
            go_module: cfg.module_for(e).to_string(),
        };
        pipeline.render(cfg, &model, &req, &mut sink)?;
        let count = sink.count();
        let _ = writeln!(out, "{:<12} -> {dir} ({count} files)", e.target);
        written += count;
    }
    let body = pipeline.lock(&model).map(|l| l.marshal());
    write_lock(out, body, &cfg.lock, args.dry_run)?;
    drop(turn);
    report(err, pipeline.diagnostics(&model), &cfg.strict)?;
    if args.dry_run {
        let _ = writeln!(out, "\ndry run: {written} files would be written");
        return Ok(());
    }
    let files = pipeline.files(&model);
    let descriptors = |names: &[String]| pipeline.descriptors(&model, names);
    compile(out, err, cfg, &entries, &args.lang, &files, &descriptors)
}
