//! Writing `buffers.lock` so that runs at the same time do not harm each other.
//!
//! buf starts one plugin process per proto directory, all on one ledger. A run
//! holds a [`Guard`] from before it reads the ledger until after it has written
//! it, so runs take turns; and [`replace`] puts the new text in place with a
//! rename, so a reader that takes no turn never meets a half-written file.

use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// One run's turn on a ledger. It ends when this is dropped, or with the process.
#[derive(Debug)]
pub struct Guard(Option<File>);

impl Guard {
    /// Whether the turn is really held. It is not for an empty path, or where
    /// the system has no place or no support for the lock file.
    pub fn is_held(&self) -> bool {
        self.0.is_some()
    }
}

/// Waits for this run's turn on the ledger at `path`. The lock is a file in the
/// system's temporary directory, named after the ledger's real path, so nothing
/// is added beside the ledger. Without one the run goes on: it is then as safe
/// as the rename alone makes it.
pub fn guard(path: &str) -> Guard {
    if path.is_empty() {
        return Guard(None);
    }
    let digest = Sha256::digest(real_path(Path::new(path)).to_string_lossy().as_bytes());
    let id: String = digest.iter().take(12).map(|b| format!("{b:02x}")).collect();
    let at = std::env::temp_dir().join(format!("buffers-{id}.lck"));
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(&at)
        // Another user's lock file can be read only, which is enough to lock it.
        .or_else(|_| File::open(&at));
    Guard(file.ok().filter(|f| f.lock().is_ok()))
}

/// The path with its links resolved, as far as it exists.
fn real_path(path: &Path) -> PathBuf {
    let whole = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    for base in whole.ancestors() {
        if let Ok(real) = fs::canonicalize(base) {
            return match whole.strip_prefix(base) {
                Ok(rest) if !rest.as_os_str().is_empty() => real.join(rest),
                _ => real,
            };
        }
    }
    whole
}

/// Why a ledger could not be written.
#[derive(Debug)]
pub enum WriteError {
    /// The file could not be opened or created.
    Open(io::Error),
    /// The file was opened and could not be filled.
    Write(io::Error),
}

/// Replaces the content of `path` in one step. A new file gets mode 0644, an
/// existing one keeps its mode, and a link stays a link to the file it names.
/// Where a rename cannot do it (a device, a directory that takes no new file)
/// the file is written directly.
pub fn replace(path: &Path, body: &[u8]) -> Result<(), WriteError> {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    // Opening it first keeps the errors of a direct write: a rename would
    // replace a file that is read only, for one.
    let old = match OpenOptions::new().write(true).open(&real) {
        Ok(f) => Some(f.metadata().map_err(WriteError::Open)?),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(WriteError::Open(e)),
    };
    let plain = match &old {
        Some(meta) => meta.is_file(),
        // A link to a file that does not exist yet: writing through it makes it.
        None => fs::symlink_metadata(&real).is_err(),
    };
    if plain && swap(&real, body, old.map(|m| m.permissions())).is_ok() {
        return Ok(());
    }
    create(&real, true)
        .map_err(WriteError::Open)?
        .write_all(body)
        .map_err(WriteError::Write)
}

/// Opens a file to fill, with mode 0644 when it is new.
fn create(path: &Path, over: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true);
    if over {
        options.create(true).truncate(true);
    } else {
        options.create_new(true);
    }
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o644);
    options.open(path)
}

/// Writes a new file beside `path` and renames it over `path`.
fn swap(path: &Path, body: &[u8], mode: Option<fs::Permissions>) -> io::Result<()> {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let n = COUNT.fetch_add(1, Ordering::Relaxed);
    let mut name = std::ffi::OsString::from(".");
    name.push(path.file_name().ok_or(ErrorKind::InvalidInput)?);
    name.push(format!(".{}-{n}.tmp", std::process::id()));
    let temp = path.with_file_name(name);
    let mut file = create(&temp, false)?;
    let done = file
        .write_all(body)
        .and_then(|()| mode.map_or(Ok(()), |m| file.set_permissions(m)))
        .and_then(|()| {
            drop(file);
            fs::rename(&temp, path)
        });
    if done.is_err() {
        let _ = fs::remove_file(&temp);
    }
    done
}
