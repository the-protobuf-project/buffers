//! Runs flatc once for all of a schema tree's Rust.
//!
//! One Rust file per schema cannot name a type of another schema: flatc writes
//! `use crate::enums_generated::*` and then the bare type name, which is not
//! there (rustc E0425). With `--rust-module-root-file` it writes one file per
//! type and a `mod.rs` that declares them all by namespace, and those resolve.
//! But it writes that `mod.rs` anew for each schema it is given, so the last one
//! wins. So flatc is given one temporary schema that includes all the others.

use crate::error::Error;
use crate::fsx::{make_temp_dir, write_file};
use crate::request::Request;
use std::fs;
use std::path::PathBuf;

/// The flags that make flatc write one module tree for a schema and all that it
/// includes.
pub(crate) const FLAGS: [&str; 2] = ["--rust-module-root-file", "--gen-all"];

/// Whether a request is for flatc's Rust.
pub(crate) fn is_rust(target: &str, language: &str) -> bool {
    target == "flatbuffers" && language == "rust"
}

/// The directory of the temporary schema, removed when dropped.
pub(crate) struct Umbrella(PathBuf);

impl Drop for Umbrella {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Points `r` at a temporary schema that includes every file it named. The
/// schema lives as long as the returned value.
pub(crate) fn umbrella(r: &mut Request) -> Result<Umbrella, Error> {
    let path = make_temp_dir("buffers-flatc-rust-")
        .map_err(|e| Error::new(format!("create flatc schema directory: {e}")))?;
    let made = Umbrella(path);
    let at = made
        .0
        .join("buffers_all.fbs")
        .to_string_lossy()
        .into_owned();
    let body: String = r
        .files
        .iter()
        .map(|f| format!("include \"{f}\";\n"))
        .collect();
    write_file(&at, body.as_bytes()).map_err(Error::new)?;
    r.files = vec![at];
    Ok(made)
}
