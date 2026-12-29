//! The pipeline that runs kiln: it compiles with kiln, builds the message graph
//! and renders a target through [`buffers_core::targets`].

use super::build;
use super::descriptors::descriptor_sets;
use super::inputs::Input;
use super::{FileMeta, Pipeline, RenderRequest, Sink};
use crate::cli::VERSION;
use crate::config::Config;
use buffers_core::diag::Diagnostic;
use buffers_core::graph::{Options, Schema};
use buffers_core::ledger::Lock;
use buffers_core::provenance::{self, Info};
use buffers_core::targets::{Rendered, Request, Target};
use buffers_langs::DescriptorSet;
use std::cell::RefCell;
use std::path::PathBuf;

/// How one target renders; tests put a fake in its place.
pub type Renderer = fn(Target, &Request<'_>) -> Rendered;

/// What a build leaves for the commands to read.
#[derive(Debug)]
pub struct Model {
    /// The message graph, with the ledger and the diagnostics it found.
    schema: Schema,
    /// The diagnostics the targets added, in the order they came.
    added: RefCell<Vec<Diagnostic>>,
    /// The encoded plugin request the graph was built from.
    request: Vec<u8>,
}

/// The pipeline of the `buffers` command.
#[derive(Debug, Clone)]
pub struct KilnPipeline {
    /// The kiln to run; None looks at `KILN`, then at PATH.
    pub kiln: Option<PathBuf>,
    /// How a target renders.
    pub renderer: Renderer,
}

impl Default for KilnPipeline {
    fn default() -> Self {
        KilnPipeline {
            kiln: None,
            renderer: Target::render,
        }
    }
}

impl Pipeline for KilnPipeline {
    type Model = Model;

    fn build(&self, cfg: &Config) -> Result<Model, String> {
        provenance::set_tool("protoc-gen-buffers");
        provenance::set_project("https://github.com/the-protobuf-project/buffers");
        let opts = Options {
            strict: cfg.strict.clone(),
            lock_path: cfg.lock.clone(),
        };
        let (schema, request) = build::built(&Input::of(cfg), &opts, self.kiln.as_deref())?;
        Ok(Model {
            schema,
            added: RefCell::new(Vec::new()),
            request,
        })
    }

    fn render(
        &self,
        _cfg: &Config,
        model: &Model,
        req: &RenderRequest<'_>,
        sink: &mut dyn Sink,
    ) -> Result<(), String> {
        let target = Target::from_name(&req.entry.target).ok_or_else(|| {
            format!(
                "unknown target \"{}\" — valid targets: {}",
                req.entry.target,
                Target::names_text()
            )
        })?;
        let info = Info {
            version: VERSION.to_string(),
            ..Info::default()
        };
        let asked = Request {
            schema: &model.schema,
            info: &info,
            languages: &req.languages,
            go_module: &req.go_module,
            lang: &req.language,
        };
        let answer = (self.renderer)(target, &asked)?;
        for f in &answer.files {
            sink.put(&f.path, f.content.as_bytes())?;
        }
        model.added.borrow_mut().extend(answer.diags);
        Ok(())
    }

    fn lock(&self, model: &Model) -> Option<Lock> {
        Some(model.schema.lock.clone())
    }

    fn diagnostics(&self, model: &Model) -> Vec<Diagnostic> {
        let mut all = model.schema.diags.clone();
        all.extend(model.added.borrow().iter().cloned());
        all
    }

    fn files(&self, model: &Model) -> Vec<FileMeta> {
        model
            .schema
            .files
            .iter()
            .map(|f| FileMeta {
                path: f.path.clone(),
                namespace: f.namespace.clone(),
                jvm_package: f.jvm_package.clone(),
                go_package: f.go_package.clone(),
                erpc: f.services.iter().any(|s| s.erpc_id != 0),
            })
            .collect()
    }

    fn descriptors(&self, model: &Model, names: &[String]) -> Result<Vec<DescriptorSet>, String> {
        descriptor_sets(&model.request, names)
    }
}
