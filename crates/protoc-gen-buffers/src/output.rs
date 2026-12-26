//! What happens after a target has rendered: the ledger is written, the
//! diagnostics are reported, and the files get their names for the response.

use crate::dupes;
use crate::lockfile::write_lock;
use crate::params::Params;
use crate::seam::{OutFile, Rendered};
use buffers_core::diag::{go_quote, parse_strict};
use std::io::Write;

/// The prefix of every line the plugin prints on stderr.
const PREFIX: &str = "protoc-gen-buffers: ";

/// Prints the warnings that the severity policy lets pass, and fails on the
/// rest. The policy is read again, as targets add diagnostics after the graph
/// was built.
pub fn report_diagnostics(
    diags: Vec<buffers_core::diag::Diagnostic>,
    spec: &str,
    stderr: &mut dyn Write,
) -> Result<(), String> {
    let strict = parse_strict(spec)?;
    let (errs, warns) = strict.partition(diags);
    for d in &warns {
        let _ = writeln!(stderr, "{PREFIX}{}", d.render_warning());
    }
    if errs.is_empty() {
        return Ok(());
    }
    for d in &errs {
        let _ = writeln!(stderr, "{PREFIX}{d}");
    }
    Err(format!("{} schema problem(s) — see above", errs.len()))
}

/// Takes the `module=` prefix off the names of the files. A file without it
/// fails the whole response, and the first such file is the one named.
pub fn strip_module(files: Vec<OutFile>, module: &str) -> Result<Vec<OutFile>, String> {
    if module.is_empty() {
        return Ok(files);
    }
    let trim = format!("{module}/");
    files
        .into_iter()
        .map(|f| match f.name.strip_prefix(&trim) {
            Some(rest) => Ok(OutFile {
                name: rest.into(),
                content: f.content,
            }),
            None => Err(format!(
                "{}: generated file does not match prefix {}",
                f.name,
                go_quote(module)
            )),
        })
        .collect()
}

/// Finishes a run: writes the ledger, even when the diagnostics fail the
/// build after it, then reports the diagnostics, then names the files.
pub fn finish(
    rendered: Rendered,
    params: &Params,
    module: &str,
    stderr: &mut dyn Write,
) -> Result<Vec<OutFile>, String> {
    write_lock(rendered.lock.as_ref(), &params.lock)?;
    report_diagnostics(rendered.diags, &params.strict, stderr)?;
    strip_module(rendered.files, module).map(dupes::hold)
}
