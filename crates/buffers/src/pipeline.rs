//! The seam between the command line and the pipeline that compiles protos.
//!
//! `generate` and `verify` do everything around the pipeline: they load the
//! config, pick the entries, print, write the ledger, report diagnostics and
//! drive the compilers. What they hand to a [`Pipeline`] is the part that needs
//! the compiled protos: building the model and rendering a target from it.
//! [`KilnPipeline`] does it with kiln; [`NotImplemented`] answers that it cannot.

/// Loads, compiles and builds the model: the steps the plugin's seam shares.
pub mod build;
/// The descriptor set input: reading it and picking the files to generate from.
pub mod descset;
/// Refuses the editions the old compiler refused.
pub mod edition;
/// The pipeline that runs kiln.
pub mod engine;
/// Turns kiln's problem report into the words of the compile error.
pub mod errors;
/// The proto files a run compiles: found under the paths, or named by a descriptor set.
pub mod inputs;
/// Finds kiln, checks its version and runs it once over the inputs.
pub mod kiln;
/// Rewrites kiln's plugin request into the one the Go tool's compiler produced.
pub mod request;

pub use engine::KilnPipeline;

use crate::config::{Config, Entry};
use buffers_core::diag::Diagnostic;
use buffers_core::ledger::Lock;

/// Receives the files a render produces, by path relative to the entry's
/// directory.
pub trait Sink {
    /// Takes one rendered file.
    fn put(&mut self, rel: &str, content: &[u8]) -> Result<(), String>;
}

/// What a compile needs to know of one proto file the model was built from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileMeta {
    /// The proto's path as the model knows it, for example `sensors/v1/sensors.proto`.
    pub path: String,
    /// The namespace its schema declares.
    pub namespace: String,
    /// Its `java_package`.
    pub jvm_package: String,
    /// Its Go package name.
    pub go_package: String,
}

/// One render: a config entry and the languages it is rendered for.
#[derive(Debug, Clone)]
pub struct RenderRequest<'a> {
    /// The entry being rendered.
    pub entry: &'a Entry,
    /// Every language the entry will ultimately produce.
    pub languages: Vec<String>,
    /// The language this render is for; empty when the entry names none.
    pub language: String,
    /// The Go module the entry's generated Go code lives in.
    pub go_module: String,
}

/// The part of the tool that needs the compiled protos.
pub trait Pipeline {
    /// The built model, passed back to the other methods and opaque to the shell.
    type Model;

    /// Loads and compiles the protos the config names and builds the model once,
    /// reading the committed ledger as it goes.
    fn build(&self, cfg: &Config) -> Result<Self::Model, String>;

    /// Renders one entry's target from the model into `sink`.
    fn render(
        &self,
        cfg: &Config,
        model: &Self::Model,
        req: &RenderRequest<'_>,
        sink: &mut dyn Sink,
    ) -> Result<(), String>;

    /// The ledger the model ended with, or `None` when it has none.
    fn lock(&self, model: &Self::Model) -> Option<Lock>;

    /// The recoverable problems found while building the model.
    fn diagnostics(&self, model: &Self::Model) -> Vec<Diagnostic>;

    /// The proto files of the model, for the package names a compile passes on.
    fn files(&self, model: &Self::Model) -> Vec<FileMeta>;
}

/// The pipeline that does not exist yet: every build fails.
#[derive(Debug, Clone, Copy, Default)]
pub struct NotImplemented;

impl Pipeline for NotImplemented {
    type Model = ();

    fn build(&self, _cfg: &Config) -> Result<(), String> {
        Err("not implemented yet".to_string())
    }

    fn render(
        &self,
        _cfg: &Config,
        _model: &(),
        _req: &RenderRequest<'_>,
        _sink: &mut dyn Sink,
    ) -> Result<(), String> {
        Err("not implemented yet".to_string())
    }

    fn lock(&self, _model: &()) -> Option<Lock> {
        None
    }

    fn diagnostics(&self, _model: &()) -> Vec<Diagnostic> {
        Vec::new()
    }

    fn files(&self, _model: &()) -> Vec<FileMeta> {
        Vec::new()
    }
}
