//! Runs nanopb_generator over the compiled protos and the emitted options.
//!
//! nanopb reads the protos themselves, as descriptor sets, and finds the options of
//! `a/b.proto` in `a/b.options` below its working directory. The protos are already
//! compiled, so they are handed over as sets in a temporary directory, which is
//! removed afterwards by a guard whose `Drop` runs on success, on failure and on an
//! early return. That way nanopb_generator starts no protoc of its own.

use crate::error::{Error, exit_text, go_quote, io_text};
use crate::fsx::{look_path, make_temp_dir, mkdir_all, write_file};
use crate::gopath::{abs, dir, join};
use crate::request::Request;
use crate::tools::{NANOPB, tools};
use std::path::{Path, PathBuf};
use std::process::Command;

/// One proto to compile: a `FileDescriptorSet` of the file and all it imports.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DescriptorSet {
    /// The path of the .proto as others import it, for example `p/v1/p.proto`.
    pub path: String,
    /// The encoded set. The file itself is the last one: nanopb generates that one
    /// and reads the others for their types.
    pub bytes: Vec<u8>,
}

/// The directory of the sets, removed when dropped.
struct Sets(PathBuf);

impl Drop for Sets {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Builds a nanopb_generator command line: only errors on the terminal, the emitted
/// options as the search path, and the sets as given.
pub(crate) fn args(r: &Request) -> Result<Vec<String>, Error> {
    let mut args: Vec<String> = ["-q", "-I", &r.schema_dir, "-D", &r.out_dir]
        .map(String::from)
        .to_vec();
    args.extend(r.flags.iter().cloned());
    args.extend(r.files.iter().cloned());
    Ok(args)
}

/// Generates the `.pb.c` and `.pb.h` of every set into the request's output
/// directory. The request's files are not read; its schema directory holds the
/// `.options` files.
pub fn run_nanopb(request: &Request, sets: &[DescriptorSet]) -> Result<(), Error> {
    run_nanopb_with(request, sets, &look_path)
}

/// Does what `run_nanopb` does, finding the generator with `find`.
pub(crate) fn run_nanopb_with(
    request: &Request,
    sets: &[DescriptorSet],
    find: &dyn Fn(&str) -> Option<PathBuf>,
) -> Result<(), Error> {
    let Some(tool) = tools().get(NANOPB) else {
        return Err(Error::new("nanopb has no generator".to_string()));
    };
    if request.language != "c" {
        return Err(Error::new(format!(
            "nanopb cannot emit {}; {} supports: c",
            go_quote(&request.language),
            tool.binary
        )));
    }
    let Some(path) = find(tool.binary) else {
        return Err(Error::new(format!(
            "{} is not on PATH, and the nanopb target needs it to produce c.\n{}",
            tool.binary,
            tool.install.detail("    ")
        )));
    };
    mkdir_all(&request.out_dir)
        .map_err(|e| Error::new(format!("create {}: {e}", request.out_dir)))?;
    let mut r = request.clone();
    r.schema_dir = abs(&r.schema_dir).map_err(Error::new)?;
    r.out_dir = abs(&r.out_dir).map_err(Error::new)?;
    let held = make_temp_dir("buffers-nanopb-")
        .map(Sets)
        .map_err(|e| Error::new(format!("create descriptor directory: {e}")))?;
    let root = held.0.to_string_lossy().into_owned();
    r.files = Vec::with_capacity(sets.len());
    for set in sets {
        let at = join(&root, &format!("{}.pb", set.path));
        mkdir_all(&dir(&at)).map_err(Error::new)?;
        write_file(&at, &set.bytes).map_err(Error::new)?;
        r.files.push(at);
    }
    invoke(&path, tool.binary, &(tool.args)(&r)?, &r.schema_dir, sets)
}

/// Runs the generator once, its output going straight to this process's streams.
/// The sets are gone when a failure is read, so it names the protos instead.
fn invoke(
    path: &Path,
    binary: &str,
    args: &[String],
    cwd: &str,
    sets: &[DescriptorSet],
) -> Result<(), Error> {
    let cause = match Command::new(path).args(args).current_dir(cwd).status() {
        Ok(s) if s.success() => return Ok(()),
        Ok(s) => exit_text(s),
        Err(e) => format!("fork/exec {}: {}", path.display(), io_text(&e)),
    };
    let protos: Vec<&str> = sets.iter().map(|s| s.path.as_str()).collect();
    Err(Error::new(format!(
        "{binary} on {}: {cause}",
        protos.join(" ")
    )))
}
