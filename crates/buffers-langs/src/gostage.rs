//! Compiles Go output through a scratch directory so the rename that follows is
//! idempotent.
//!
//! flatc re-emits PascalCase every run. Renaming in the output directory would
//! leave last run's snake_case files beside this run's PascalCase ones, and
//! deduping the pair produces create_sensor_request.go alongside
//! create_sensor_request2.go, a package declaring every type twice.

use crate::error::{Error, io_text};
use crate::fsx::{make_temp_dir, mkdir_all, write_file};
use crate::gofiles::rename_go_files;
use crate::gopath::{dir, join, rel, walk};
use crate::request::Request;
use crate::run::run;
use std::fs;
use std::path::PathBuf;

/// Removes the staging directory when dropped. A failure to remove it leaks a
/// directory the OS will reap and has no bearing on the generated code.
struct Staging(PathBuf);

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Compiles a request whose output needs Go file names fixed: the generator
/// writes into a scratch directory, the names are corrected there, and the result
/// is moved into place, which makes a rerun replace rather than accumulate.
pub fn run_with_go_rename(request: &Request) -> Result<usize, Error> {
    let path = make_temp_dir("buffers-go-")
        .map_err(|e| Error::new(format!("create staging directory: {e}")))?;
    let staging = Staging(path);
    let staging_dir = staging.0.to_string_lossy().into_owned();

    let mut r = request.clone();
    r.out_dir = staging_dir.clone();
    run(&r)?;

    let renamed = rename_go_files(&staging_dir)?;
    move_tree(&staging_dir, &request.out_dir).map_err(|e| e.with_renamed(renamed))?;
    Ok(renamed)
}

/// Moves everything under `src` into `dst`, overwriting. Files are copied rather
/// than renamed because the staging directory is likely on a different filesystem
/// from the output tree, where a rename fails rather than falling back.
pub(crate) fn move_tree(src: &str, dst: &str) -> Result<(), Error> {
    for entry in walk(src).map_err(Error::new)? {
        let relative = rel(src, &entry.path).ok_or_else(|| {
            Error::new(format!("Rel: can't make {} relative to {src}", entry.path))
        })?;
        let target = join(dst, &relative);
        if entry.is_dir {
            mkdir_all(&target).map_err(Error::new)?;
            continue;
        }
        mkdir_all(&dir(&target)).map_err(Error::new)?;
        let body = fs::read(&entry.path)
            .map_err(|e| Error::new(format!("open {}: {}", entry.path, io_text(&e))))?;
        write_file(&target, &body).map_err(Error::new)?;
    }
    Ok(())
}
