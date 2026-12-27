//! File system helpers: PATH lookup, directories with Go's modes, staging.

use crate::error::{io_text, path_err};
use crate::progname::{has_directory, program_names};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// Reports whether a path is a file with an execute bit.
fn executable(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if meta.is_dir() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// Finds an executable on PATH, as `exec.LookPath` does; a hit in a relative
/// PATH entry counts as a miss.
pub(crate) fn look_path(file: &str) -> Option<PathBuf> {
    let names = program_names(file);
    if has_directory(file) {
        return names.into_iter().map(PathBuf::from).find(|p| executable(p));
    }
    let path = std::env::var_os("PATH").filter(|p| !p.is_empty())?;
    for dir in std::env::split_paths(&path) {
        let dir = if dir.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            dir
        };
        let candidates = names.iter().map(|n| dir.join(n));
        if let Some(hit) = candidates.into_iter().find(|p| executable(p)) {
            return hit.is_absolute().then_some(hit);
        }
    }
    None
}

/// Creates a directory and its parents with mode 0755.
pub(crate) fn mkdir_all(path: &str) -> Result<(), String> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o755);
    }
    builder
        .create(path)
        .map_err(|e| path_err("mkdir", path, &e))
}

/// Writes a file with mode 0644, replacing any content.
pub(crate) fn write_file(path: &str, body: &[u8]) -> Result<(), String> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o644);
    }
    let mut file = options.open(path).map_err(|e| path_err("open", path, &e))?;
    file.write_all(body)
        .map_err(|e| path_err("write", path, &e))
}

/// Creates a fresh directory under the OS temp root, as `os.MkdirTemp` does.
pub(crate) fn make_temp_dir(prefix: &str) -> Result<PathBuf, String> {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    for _ in 0..10_000 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let name = format!(
            "{prefix}{}",
            u64::from(nanos) * 1_000 + u64::from(n) + u64::from(std::process::id())
        );
        let path = std::env::temp_dir().join(name);
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(path_err("mkdir", &path.to_string_lossy(), &e)),
        }
    }
    Err(format!(
        "mkdir {prefix}: {}",
        io_text(&std::io::ErrorKind::AlreadyExists.into())
    ))
}
