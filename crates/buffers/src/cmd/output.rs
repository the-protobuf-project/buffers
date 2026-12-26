//! What a run writes: the rendered files, the ordinal ledger and the diagnostics.

use super::gopath::{dir, join};
use crate::goio;
use crate::pipeline::Sink;
use buffers_core::diag::{Diagnostic, parse_strict};
use std::io::Write;

/// Writes rendered files beneath a directory, or only reports them.
pub struct DiskSink<'a> {
    /// The directory every path is joined to.
    dir: String,
    /// Report instead of writing.
    dry_run: bool,
    /// Where the dry-run lines go.
    out: &'a mut dyn Write,
    /// How many files were put.
    count: usize,
}

impl<'a> DiskSink<'a> {
    /// A sink for `dir` that prints its dry-run lines to `out`.
    pub fn new(dir: &str, dry_run: bool, out: &'a mut dyn Write) -> Self {
        DiskSink {
            dir: dir.to_string(),
            dry_run,
            out,
            count: 0,
        }
    }

    /// How many files were put so far.
    pub fn count(&self) -> usize {
        self.count
    }
}

impl Sink for DiskSink<'_> {
    fn put(&mut self, rel: &str, content: &[u8]) -> Result<(), String> {
        self.count += 1;
        let path = join(&self.dir, rel);
        if self.dry_run {
            let _ = writeln!(self.out, "  would write {path} ({} bytes)", content.len());
            return Ok(());
        }
        make_dir(&dir(&path)).map_err(|e| e.to_string())?;
        std::fs::write(&path, content).map_err(|e| goio::open_error(&path, &e))
    }
}

/// Creates a directory and its parents; the error reads as Go's `create`.
fn make_dir(path: &str) -> Result<(), String> {
    std::fs::create_dir_all(path)
        .map_err(|e| format!("create {path}: mkdir {path}: {}", goio::reason(&e)))
}

/// Persists the ordinal ledger, once for the whole run. Nothing happens for an
/// empty path or a run without a ledger.
pub fn write_lock(
    out: &mut dyn Write,
    body: Option<String>,
    path: &str,
    dry_run: bool,
) -> Result<(), String> {
    let Some(body) = body else {
        return Ok(());
    };
    if path.is_empty() {
        return Ok(());
    }
    if dry_run {
        let _ = writeln!(out, "  would write {path} ({} bytes)", body.len());
        return Ok(());
    }
    let parent = dir(path);
    std::fs::create_dir_all(&parent)
        .map_err(|e| format!("mkdir {parent}: {}", goio::reason(&e)))?;
    std::fs::write(path, body).map_err(|e| goio::open_error(path, &e))
}

/// Prints the diagnostics and fails on the ones the strictness spec makes errors.
pub fn report(err: &mut dyn Write, diags: Vec<Diagnostic>, spec: &str) -> Result<(), String> {
    let strict = parse_strict(spec)?;
    let (errors, warnings) = strict.partition(diags);
    for d in &warnings {
        let _ = writeln!(err, "warning: {d}");
    }
    for d in &errors {
        let _ = writeln!(err, "error: {d}");
    }
    if errors.is_empty() {
        return Ok(());
    }
    Err(format!("{} schema problem(s) — see above", errors.len()))
}
