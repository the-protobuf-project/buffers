//! Runs the compilers.
//!
//! A missing compiler is reported as a missing compiler with the install line,
//! not as an exec error; and a compiler that runs and fails has its own
//! diagnostics forwarded rather than summarized, because flatc's message about a
//! schema is more useful than anything this crate could say about flatc.

use crate::error::{Error, NO_TOOLCHAIN, exit_text, go_quote, io_text};
use crate::flatcrust::{is_rust, umbrella};
use crate::fsx::{look_path, mkdir_all};
use crate::generators::check_generator;
use crate::gopath::abs;
use crate::request::{Request, Tool};
use crate::tools::{FLATCC, tool_key, tools};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Compiles one request.
///
/// The command runs with its working directory set to the schema directory, so
/// the file arguments, which are relative to it and appear verbatim in the
/// compiler's diagnostics, stay short and recognizable. Every other path handed
/// to the compiler is made absolute first: a relative -I or -o would otherwise be
/// resolved against that new working directory.
pub fn run(request: &Request) -> Result<(), Error> {
    run_with(request, &look_path)
}

/// Compiles one request, finding the compiler with `find`. Tests give it a lookup
/// that answers with a stand-in compiler, because swapping PATH under a running
/// test process would race the other tests.
pub(crate) fn run_with(
    request: &Request,
    find: &dyn Fn(&str) -> Option<PathBuf>,
) -> Result<(), Error> {
    let mut r = request.clone();
    let Some(tool) = tools().get(tool_key(&r.target, &r.language)) else {
        return Err(Error::no_toolchain(format!(
            "{NO_TOOLCHAIN} for target {}: its code generation is driven by the consuming build \
(colcon for ros, Gradle for wire), not by a standalone compiler",
            go_quote(&r.target)
        )));
    };
    let Some(path) = find(tool.binary) else {
        return Err(Error::new(format!(
            "{} is not on PATH, and the {} target needs it to produce {}.\n{}",
            tool.binary,
            r.target,
            r.language,
            tool.install.detail("    ")
        )));
    };
    mkdir_all(&r.out_dir).map_err(|e| Error::new(format!("create {}: {e}", r.out_dir)))?;
    r.schema_dir = abs(&r.schema_dir).map_err(Error::new)?;
    r.out_dir = abs(&r.out_dir).map_err(Error::new)?;
    check_generator(&r)?;

    let _umbrella = if is_rust(&r.target, &r.language) {
        Some(umbrella(&mut r)?)
    } else {
        None
    };
    for batch in batches(tool, &r.files) {
        let mut one = r.clone();
        one.files = batch;
        if tool_key(&one.target, &one.language) == FLATCC {
            crate::flatcc::invoke(&path, tool, &one)?;
        } else {
            invoke(&path, tool, &one)?;
        }
    }
    Ok(())
}

/// Splits the file list into the groups one invocation each takes: the whole list
/// for every compiler here except Thrift's.
fn batches(tool: &Tool, files: &[String]) -> Vec<Vec<String>> {
    if !tool.per_file {
        return vec![files.to_vec()];
    }
    files.iter().map(|f| vec![f.clone()]).collect()
}

/// Runs the compiler once, its output going straight to this process's streams.
fn invoke(path: &Path, tool: &Tool, r: &Request) -> Result<(), Error> {
    let args = (tool.args)(r)?;
    let status = Command::new(path)
        .args(&args)
        .current_dir(&r.schema_dir)
        .status();
    let cause = match status {
        Ok(s) if s.success() => return Ok(()),
        Ok(s) => exit_text(s),
        Err(e) if !Path::new(&r.schema_dir).is_dir() => {
            format!("chdir {}: {}", r.schema_dir, io_text(&e))
        }
        Err(e) => format!("fork/exec {}: {}", path.display(), io_text(&e)),
    };
    Err(Error::new(format!(
        "{} {}: {cause}",
        tool.binary,
        args.join(" ")
    )))
}
