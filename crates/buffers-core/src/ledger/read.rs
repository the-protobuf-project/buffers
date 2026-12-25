//! Reading `buffers.lock`.
//!
//! Port of `LoadLock` and `ParseLock` in `lock.go`. The decoding is strict: an
//! unknown key or a repeated key is an error, only the first document is read,
//! and the version must be 1. The wrappers (`read P: ...`, `parse P: ...`) and the
//! version sentence are Go's, byte for byte.

use super::lock::{LOCK_VERSION, Lock};
use super::read_err::{
    cannot_unmarshal, duplicate_key, first_definition, go_type_of, type_error, unknown_field,
};
use super::read_raw::RawLock;

/// Reads a ledger from disk. An empty path is an empty ledger and so is a
/// missing file; an unreadable or malformed one is an error.
pub fn load_lock(path: &str) -> Result<Lock, String> {
    if path.is_empty() {
        return Ok(Lock::new());
    }
    match std::fs::read(path) {
        Ok(data) => parse_lock(&data, path),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Lock::new()),
        Err(e) => Err(format!("read {path}: {}", go_io_error(&e, path))),
    }
}

/// Go's text for an I/O error: `open P: permission denied`.
fn go_io_error(e: &std::io::Error, path: &str) -> String {
    match e.kind() {
        std::io::ErrorKind::PermissionDenied => format!("open {path}: permission denied"),
        _ if e.raw_os_error() == Some(21) => format!("read {path}: is a directory"),
        _ => format!("open {path}: {e}"),
    }
}

/// Decodes a ledger. `source` names it in the errors.
pub fn parse_lock(data: &[u8], source: &str) -> Result<Lock, String> {
    let raw = decode(data).map_err(|e| format!("parse {source}: {e}"))?;
    if raw.version != LOCK_VERSION {
        return Err(format!(
            "parse {source}: ledger version {} is not supported by this build (expected {LOCK_VERSION})",
            raw.version
        ));
    }
    Ok(raw.into())
}

/// Decodes the first document, with Go's error texts where they can be matched.
fn decode(data: &[u8]) -> Result<RawLock, String> {
    let mut input = data;
    let mut docs = serde_saphyr::read_with_options::<_, RawLock>(&mut input, options());
    match docs.next() {
        None => Err("EOF".to_string()),
        Some(Ok(lock)) => Ok(lock),
        Some(Err(e)) => Err(describe(&e, data)),
    }
}

/// The reader's settings, chosen to resolve scalars the way yaml.v3 does:
/// `0777` is octal, `yes` and `on` are text, and errors carry no snippet.
fn options() -> serde_saphyr::Options {
    let mut o = serde_saphyr::Options::default();
    o.legacy_octal_numbers = true;
    o.strict_booleans = true;
    o.with_snippet = false;
    o.non_finite_float_policy = serde_saphyr::NonFiniteFloatPolicy::PassThrough;
    o
}

/// Rebuilds yaml.v3's sentence for an unknown key; any other error keeps the
/// reader's own text, prefixed as yaml.v3 prefixes its errors.
fn describe(e: &serde_saphyr::Error, data: &[u8]) -> String {
    let text = e.to_string();
    let at = e.location();
    let line = at.map_or(0, |l| l.line() as usize);
    if let Some(msg) = cannot_unmarshal(&text) {
        return type_error(line, msg);
    }
    if let Some(key) = duplicate_key(&text) {
        let column = at.map_or(1, |l| l.column() as usize);
        if let Some(first) = first_definition(data, key, line, column) {
            let msg = format!("mapping key \"{key}\" already defined at line {first}");
            return type_error(line, &msg);
        }
    }
    if let Some(rest) = text.split("unknown field `").nth(1) {
        let field = rest.split('`').next().unwrap_or_default();
        let expected: Vec<String> = rest
            .split("expected")
            .nth(1)
            .map(|l| l.split('`').skip(1).step_by(2).map(String::from).collect())
            .unwrap_or_default();
        return unknown_field(line, field, go_type_of(&expected));
    }
    format!("yaml: {text}")
}
