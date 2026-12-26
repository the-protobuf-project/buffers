//! Go's wording for I/O errors, so that messages match the Go tool.

use std::io::{Error, ErrorKind};

/// The reason Go prints after `op PATH: ` for an I/O error.
pub fn reason(err: &Error) -> String {
    match err.kind() {
        ErrorKind::NotFound => "no such file or directory".to_string(),
        ErrorKind::PermissionDenied => "permission denied".to_string(),
        ErrorKind::IsADirectory => "is a directory".to_string(),
        ErrorKind::NotADirectory => "not a directory".to_string(),
        ErrorKind::AlreadyExists => "file exists".to_string(),
        _ => lower_first(&strip_code(&err.to_string())),
    }
}

/// The text of a failed `os.ReadFile`: a directory opens and fails on read.
pub fn read_error(path: &str, err: &Error) -> String {
    if err.kind() == ErrorKind::IsADirectory {
        format!("read {path}: is a directory")
    } else {
        open_error(path, err)
    }
}

/// The text of a failed open: `open PATH: reason`.
pub fn open_error(path: &str, err: &Error) -> String {
    format!("open {path}: {}", reason(err))
}

/// Drops the ` (os error N)` that Rust appends.
fn strip_code(text: &str) -> String {
    match text.rfind(" (os error ") {
        Some(i) => text[..i].to_string(),
        None => text.to_string(),
    }
}

/// Lower-cases the first letter, as Go's error strings are written.
fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}
