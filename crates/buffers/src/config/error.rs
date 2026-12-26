//! The errors of loading a config, with the texts the Go loader printed.

use std::fmt;

/// Why a config could not be loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// The file could not be read; holds the path and the reason.
    Read {
        /// The path as the caller gave it.
        path: String,
        /// The text after `read PATH: `, for example `open PATH: no such file or directory`.
        reason: String,
    },
    /// The file is not valid YAML for the model; holds the path and the reason.
    Parse {
        /// The path as the caller gave it.
        path: String,
        /// The parser's own message.
        reason: String,
    },
    /// The file parsed but broke one or more rules.
    Invalid {
        /// The path as the caller gave it.
        path: String,
        /// Every problem, sorted.
        problems: Vec<String>,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, reason } => write!(f, "read {path}: {reason}"),
            Self::Parse { path, reason } => write!(f, "parse {path}: {reason}"),
            Self::Invalid { path, problems } => {
                write!(
                    f,
                    "{path}: {} problem(s):\n  - {}",
                    problems.len(),
                    problems.join("\n  - ")
                )
            }
        }
    }
}

impl std::error::Error for ConfigError {}

/// Spells an I/O error the way Go's os package does, for the cases it names.
pub(crate) fn go_io_reason(path: &str, err: &std::io::Error) -> String {
    use std::io::ErrorKind;
    match err.kind() {
        ErrorKind::NotFound => format!("open {path}: no such file or directory"),
        ErrorKind::PermissionDenied => format!("open {path}: permission denied"),
        ErrorKind::IsADirectory => format!("read {path}: is a directory"),
        _ => format!(
            "open {path}: {}",
            lower_first(&strip_os_code(&err.to_string()))
        ),
    }
}

/// Drops the ` (os error N)` tail Rust adds.
fn strip_os_code(text: &str) -> String {
    match text.find(" (os error") {
        Some(at) => text[..at].to_string(),
        None => text.to_string(),
    }
}

/// Lower-cases the first letter, as Go's syscall messages are.
fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}
