//! Writing the ordinal ledger.
//!
//! The ledger is read with the working directory as its base, so it is written
//! there too, directly, and not through the response of the plugin, which lands
//! in an output directory the plugin is never told. Both ends then name one
//! file, and runs of several targets share it. A run writes it whether or not
//! the schema's problems fail the build afterwards, and not atomically.

use buffers_core::ledger::Lock;
use std::io;
use std::path::Path;

/// Returns the text of an I/O error as Go gives it: no "(os error N)", and
/// the first letter in lower case, as in "permission denied".
fn reason(e: &io::Error) -> String {
    let text = e.to_string();
    let text = text.split(" (os error").next().unwrap_or(&text);
    let mut chars = text.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Makes a directory and its parents, with mode 0755 where the system has modes.
fn make_dir(dir: &Path) -> io::Result<()> {
    let mut b = std::fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o755);
    b.create(dir)
}

/// Says which directory Go's MkdirAll would name when making dir failed, and
/// why: the first part of the path that exists and is no directory, or else the
/// first part that does not exist yet.
fn mkdir_failure<'a>(dir: &'a Path, e: &io::Error) -> (&'a Path, String) {
    let mut chain: Vec<&Path> = dir.ancestors().collect();
    chain.reverse();
    if let Some(p) = chain
        .iter()
        .find(|p| std::fs::metadata(p).is_ok_and(|m| !m.is_dir()))
    {
        return (p, "not a directory".into());
    }
    let missing = chain
        .iter()
        .find(|p| !p.as_os_str().is_empty() && !p.exists());
    (missing.copied().unwrap_or(dir), reason(e))
}

/// Writes a file, created with mode 0644 where the system has modes.
fn write_file(path: &str, body: &str) -> io::Result<()> {
    use std::io::Write;
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o644);
    o.open(path)?.write_all(body.as_bytes())
}

/// Persists the ledger at path. An empty path, or no ledger, writes nothing.
/// The directory of path is made when it is not the working directory.
pub fn write_lock(lock: Option<&Lock>, path: &str) -> Result<(), String> {
    let Some(lock) = lock.filter(|_| !path.is_empty()) else {
        return Ok(());
    };
    let body = lock.marshal();
    if let Some(dir) = Path::new(path)
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
    {
        make_dir(dir).map_err(|e| {
            let (at, why) = mkdir_failure(dir, &e);
            format!("create {}: mkdir {}: {why}", dir.display(), at.display())
        })?;
    }
    write_file(path, &body).map_err(|e| format!("write {path}: open {path}: {}", reason(&e)))
}
