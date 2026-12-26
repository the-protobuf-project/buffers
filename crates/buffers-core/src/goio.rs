//! Go's wording of I/O errors, once.
//!
//! The copies this replaces did not all agree, and a message is output, so each
//! behaviour keeps its own name: `reason` with `read_error` and `open_error`
//! (the commands), `config_open_reason` (the config loader), `lock_open_reason`
//! (the ledger reader), `go_text` (the plugin's ledger writer) and `os_text`
//! (the toolchain drivers). They differ only for errors Rust built itself, such
//! as `ErrorKind::AlreadyExists.into()`, and for texts with an odd `(os error`.

use std::io::{Error, ErrorKind};

/// Lower-cases the first letter, as Go's error strings are written.
fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The text up to the last ` (os error `, the tail Rust appends.
fn strip_last(text: &str) -> String {
    match text.rfind(" (os error ") {
        Some(i) => text[..i].to_string(),
        None => text.to_string(),
    }
}

/// The text up to the first ` (os error`, with or without the code after it.
fn strip_first(text: &str) -> String {
    match text.find(" (os error") {
        Some(i) => text[..i].to_string(),
        None => text.to_string(),
    }
}

/// The command wording: the reason Go prints after `op PATH: `. Five kinds are
/// spelled as Go spells them; any other is Rust's text, lower-cased, with the
/// text after the last ` (os error ` cut.
pub fn reason(err: &Error) -> String {
    match err.kind() {
        ErrorKind::NotFound => "no such file or directory".to_string(),
        ErrorKind::PermissionDenied => "permission denied".to_string(),
        ErrorKind::IsADirectory => "is a directory".to_string(),
        ErrorKind::NotADirectory => "not a directory".to_string(),
        ErrorKind::AlreadyExists => "file exists".to_string(),
        _ => lower_first(&strip_last(&err.to_string())),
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

/// The plugin's wording: Rust's text, cut at the first ` (os error` and
/// lower-cased. Unlike `reason`, no kind is respelled.
pub fn go_text(err: &Error) -> String {
    lower_first(&strip_first(&err.to_string()))
}

/// The config loader's wording of a failed read of `path`. It is `read_error`
/// except that other errors go through `go_text`, and `AlreadyExists` and
/// `NotADirectory` are Rust's own texts.
pub fn config_open_reason(path: &str, err: &Error) -> String {
    match err.kind() {
        ErrorKind::NotFound => format!("open {path}: no such file or directory"),
        ErrorKind::PermissionDenied => format!("open {path}: permission denied"),
        ErrorKind::IsADirectory => format!("read {path}: is a directory"),
        _ => format!("open {path}: {}", go_text(err)),
    }
}

/// The ledger reader's wording of a failed read of `path`: errors with OS code
/// 21 are a directory, those with code 20 are "not a directory" as Go says it,
/// and any other kind but a denial keeps Rust's full text, code included.
pub fn lock_open_reason(path: &str, err: &Error) -> String {
    match err.kind() {
        ErrorKind::PermissionDenied => format!("open {path}: permission denied"),
        _ if err.raw_os_error() == Some(21) => format!("read {path}: is a directory"),
        _ if err.raw_os_error() == Some(20) => format!("open {path}: not a directory"),
        _ => format!("open {path}: {err}"),
    }
}

/// The toolchain drivers' wording: Rust's text lower-cased, the ` (os error N)`
/// tail cut only when the error carries an OS code.
pub fn os_text(err: &Error) -> String {
    let full = err.to_string();
    let text = match full.rfind(" (os error ") {
        Some(i) if err.raw_os_error().is_some() => &full[..i],
        _ => full.as_str(),
    };
    lower_first(text)
}
