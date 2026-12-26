//! Files and directories as Go's `os` package makes them: the modes, and the
//! words of the error, which name the path that was in the way.

use crate::goio;
use std::fs;
use std::io::Write;

/// Creates a directory and its parents with mode 0755, as `os.MkdirAll` does.
/// A path that exists as a file is "not a directory"; when a parent cannot be
/// made, the error names that parent.
pub fn mkdir_all(path: &str) -> Result<(), String> {
    match fs::metadata(path) {
        Ok(m) if m.is_dir() => return Ok(()),
        Ok(_) => return Err(format!("mkdir {path}: not a directory")),
        Err(_) => {}
    }
    let trimmed = path.trim_end_matches('/');
    let name_at = trimmed.rfind('/').map_or(0, |i| i + 1);
    if name_at > 1 {
        mkdir_all(&path[..name_at - 1])?;
    }
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o755);
    }
    match builder.create(path) {
        Ok(()) => Ok(()),
        Err(_) if fs::symlink_metadata(path).is_ok_and(|m| m.is_dir()) => Ok(()),
        Err(e) => Err(format!("mkdir {path}: {}", goio::reason(&e))),
    }
}

/// Writes a file with mode 0644, replacing its content, as `os.WriteFile` does.
pub fn write_file(path: &str, body: &[u8]) -> Result<(), String> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o644);
    }
    let mut file = options.open(path).map_err(|e| goio::open_error(path, &e))?;
    file.write_all(body)
        .map_err(|e| format!("write {path}: {}", goio::reason(&e)))
}
