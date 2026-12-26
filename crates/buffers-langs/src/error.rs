//! The error of this crate, and the Go-style texts it is built from.

use std::fmt;
use std::io;
use std::process::ExitStatus;

/// The text of the error that reports a target with no one-shot compiler.
pub const NO_TOOLCHAIN: &str = "no toolchain to invoke";

/// A failure of a compile, a rename or a probe, carrying the finished message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    message: String,
    no_toolchain: bool,
    renamed: usize,
}

impl Error {
    /// Builds an error from its finished message.
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Error {
            message: message.into(),
            no_toolchain: false,
            renamed: 0,
        }
    }

    /// Builds the error of a target that has no compiler to drive.
    pub(crate) fn no_toolchain(message: impl Into<String>) -> Self {
        Error {
            message: message.into(),
            no_toolchain: true,
            renamed: 0,
        }
    }

    /// Records how many files a rename had moved when it failed.
    pub(crate) fn with_renamed(mut self, renamed: usize) -> Self {
        self.renamed = renamed;
        self
    }

    /// Reports whether the failure is that the target has no toolchain to invoke.
    pub fn is_no_toolchain(&self) -> bool {
        self.no_toolchain
    }

    /// Returns how many files a Go rename had moved before it failed, else 0.
    pub fn renamed(&self) -> usize {
        self.renamed
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

/// Quotes a string the way Go's `%q` does.
pub(crate) fn go_quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() && (c as u32) < 0x100 => {
                out.push_str(&format!("\\x{:02x}", c as u32))
            }
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Words an I/O error the way Go's syscall errors read: lowercase, no code.
pub(crate) fn io_text(e: &io::Error) -> String {
    let full = e.to_string();
    let text = match full.rfind(" (os error ") {
        Some(i) if e.raw_os_error().is_some() => &full[..i],
        _ => full.as_str(),
    };
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Words a failed file operation as Go's `PathError` does: `op path: reason`.
pub(crate) fn path_err(op: &str, path: &str, e: &io::Error) -> String {
    format!("{op} {path}: {}", io_text(e))
}

/// Words a child's exit the way Go's `ExitError` does.
pub(crate) fn exit_text(status: ExitStatus) -> String {
    if let Some(code) = status.code() {
        return format!("exit status {code}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(sig) = status.signal() {
            let name = match sig {
                1 => "hangup",
                2 => "interrupt",
                6 => "aborted",
                9 => "killed",
                11 => "segmentation fault",
                15 => "terminated",
                _ => return format!("signal: signal {sig}"),
            };
            return format!("signal: {name}");
        }
    }
    status.to_string()
}
