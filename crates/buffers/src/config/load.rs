//! Reading, parsing, checking and resolving a config file.

use std::path::Path;

use super::decode;
use super::error::go_io_reason;
use super::gopath;
use super::{Config, ConfigError, FILE_NAME};

/// Tells what a text with no readable document is: Go's decoder reports the end
/// of input when nothing but blank lines and comments is there, and a missing
/// node for a lone `...`; any other content is a null document, an empty config.
fn no_document(text: &str) -> Result<Option<Config>, String> {
    let first = text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'));
    match first {
        None => Err("EOF".to_string()),
        Some(l) if l.starts_with("...") => {
            Err("yaml: did not find expected node content".to_string())
        }
        Some(_) => Ok(None),
    }
}

/// Reads and validates a config file; an empty path means `buffers.yaml`.
///
/// The returned paths are all resolved relative to the config file's directory,
/// so a caller never has to know where it was invoked from.
pub fn load(path: &str) -> Result<Config, ConfigError> {
    let path = if path.is_empty() { FILE_NAME } else { path };
    let data = std::fs::read(path).map_err(|e| ConfigError::Read {
        path: path.to_string(),
        reason: go_io_reason(path, &e),
    })?;
    let parse_err = |reason: String| ConfigError::Parse {
        path: path.to_string(),
        reason,
    };
    let text = decode::text(data).map_err(parse_err)?;
    // Only the first document is read, as the Go decoder reads one, so a later
    // one is never looked at; a file with none is an error, while an explicit
    // null document is an empty config.
    let mut input = text.as_bytes();
    let mut docs = serde_saphyr::read::<_, Option<Config>>(&mut input);
    let first = match docs.next() {
        Some(Ok(doc)) => doc,
        Some(Err(e)) => return Err(parse_err(e.to_string())),
        None => no_document(&text).map_err(parse_err)?,
    };
    let mut cfg = first.unwrap_or_default();
    cfg.validate(path)?;
    cfg.resolve(&gopath::dir(Path::new(path)));
    Ok(cfg)
}
