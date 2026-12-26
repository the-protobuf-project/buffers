//! Runs flatcc over a temporary copy of the schema tree.
//!
//! flatcc lacks an attribute declaration that flatc has built in (see
//! `flatcc_decl`), and the emitted `.fbs` files must stay as they are for flatc.
//! So the schemas are copied, the declarations are added to the copy only, flatcc
//! runs in the copy, and the copy is removed afterwards by a guard whose `Drop`
//! runs on success, on failure and on an early return. flatcc's messages name the
//! copy; they are shown with the real schema directory instead.

use crate::error::{Error, exit_text, io_text};
use crate::flatcc_decl::declare;
use crate::flatcc_limits::explain;
use crate::fsx::{make_temp_dir, mkdir_all, write_file};
use crate::gopath::{dir, join, rel, walk};
use crate::request::{Request, Tool};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The copy of the schema tree, removed when dropped, and the schema files in it
/// as paths relative to the tree.
struct Staged(PathBuf, Vec<String>);

impl Drop for Staged {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Copies every `.fbs` file below `schema_dir`, adding the declarations flatcc
/// needs to the files that use the attributes.
fn stage(schema_dir: &str) -> Result<Staged, Error> {
    let path = make_temp_dir("buffers-flatcc-")
        .map_err(|e| Error::new(format!("create flatcc copy directory: {e}")))?;
    let mut staged = Staged(path, Vec::new());
    let root = staged.0.to_string_lossy().into_owned();
    for entry in walk(schema_dir).map_err(Error::new)? {
        let Some(relative) = rel(schema_dir, &entry.path) else {
            continue;
        };
        if entry.is_dir || !relative.ends_with(".fbs") {
            continue;
        }
        let target = join(&root, &relative);
        mkdir_all(&dir(&target)).map_err(Error::new)?;
        let body = fs::read(&entry.path)
            .map_err(|e| Error::new(format!("open {}: {}", entry.path, io_text(&e))))?;
        write_file(&target, &declare(&body)).map_err(Error::new)?;
        staged.1.push(relative);
    }
    Ok(staged)
}

/// Runs flatcc once for `r`, in a copy of its schema directory. Its messages go
/// to this process's streams, with the copy's path replaced by the real one. A
/// refusal that is one of the known limits ends as an explanation of it.
pub(crate) fn invoke(path: &Path, tool: &Tool, r: &Request) -> Result<(), Error> {
    let staged = stage(&r.schema_dir)?;
    let root = staged.0.to_string_lossy().into_owned();
    let mut names = vec![root.clone()];
    if let Ok(canonical) = fs::canonicalize(&staged.0) {
        names.push(canonical.to_string_lossy().into_owned());
    }
    // The longer name first: a path can hold the shorter one.
    names.sort_by_key(|n| std::cmp::Reverse(n.len()));
    let real = |s: &str| {
        names.iter().fold(s.to_string(), |acc, n| {
            acc.replace(n.as_str(), &r.schema_dir)
        })
    };
    let mut inside = r.clone();
    inside.schema_dir = root.clone();
    let args = (tool.args)(&inside)?;
    let shown = format!("{} {}", tool.binary, real(&args.join(" ")));
    let output = Command::new(path).args(&args).current_dir(&root).output();
    let output = output.map_err(|e| {
        Error::new(format!(
            "{shown}: fork/exec {}: {}",
            path.display(),
            io_text(&e)
        ))
    })?;
    let stdout = real(&String::from_utf8_lossy(&output.stdout));
    let stderr = real(&String::from_utf8_lossy(&output.stderr));
    let _ = std::io::stdout().write_all(stdout.as_bytes());
    let _ = std::io::stderr().write_all(stderr.as_bytes());
    if output.status.success() {
        return Ok(());
    }
    let said = format!("{stderr}{stdout}");
    Err(match explain(&said, &r.schema_dir, &staged.1, &r.files) {
        Some(text) => Error::new(text),
        None => Error::new(format!("{shown}: {}", exit_text(output.status))),
    })
}
