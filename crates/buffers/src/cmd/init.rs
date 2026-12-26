//! `buffers init`: writes a starter buffers.yaml.

use crate::config::{FILE_NAME, STARTER};
use crate::goio;
use std::fs::OpenOptions;
use std::io::Write;

/// Writes the starter config into the working directory. An existing file is
/// kept unless `force` is set.
pub fn run(force: bool, out: &mut dyn Write) -> Result<(), String> {
    if std::fs::metadata(FILE_NAME).is_ok() && !force {
        return Err(format!(
            "{FILE_NAME} already exists; pass --force to overwrite it"
        ));
    }
    write_file(STARTER.as_bytes()).map_err(|e| goio::open_error(FILE_NAME, &e))?;
    let _ = writeln!(out, "wrote {FILE_NAME}");
    Ok(())
}

/// Creates or truncates the file with mode 0644, as `os.WriteFile` does.
fn write_file(body: &[u8]) -> std::io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o644);
    options.open(FILE_NAME)?.write_all(body)
}
