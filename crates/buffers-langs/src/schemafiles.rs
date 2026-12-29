//! Finds the schema a target emitted, so a compile does not have to be told what
//! to compile.

use crate::error::Error;
use crate::gopath::{ext, rel, walk};

/// Lists the schema files a target emitted, relative to its directory and sorted.
pub fn schema_files(dir: &str, extension: &str) -> Result<Vec<String>, Error> {
    let mut out = Vec::new();
    for entry in walk(dir).map_err(Error::new)? {
        if entry.is_dir || ext(&entry.path) != extension {
            continue;
        }
        if let Some(relative) = rel(dir, &entry.path) {
            out.push(relative);
        }
    }
    out.sort();
    Ok(out)
}

/// Returns the schema file extension a target emits.
pub fn extension(target: &str) -> &'static str {
    match target {
        "flatbuffers" => ".fbs",
        "capnp" => ".capnp",
        "thrift" => ".thrift",
        "nanopb" => ".options",
        "erpc" => ".erpc",
        _ => "",
    }
}
