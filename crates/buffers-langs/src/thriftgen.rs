//! Asks the installed thrift which generators it has, because the answer moves
//! between releases and no list compiled into this crate can track it.
//!
//! Thrift 0.24 generates `mmd` (Mermaid) and has no `swift`; the thrift Ubuntu
//! packages generates `swift` and has no `mmd`. A static list is wrong on one of
//! them whatever it says, so the compiler is the authority on what it can do.

use crate::fsx::look_path;
use std::collections::HashSet;
use std::process::Command;
use std::sync::OnceLock;

/// Collects the generator names in the "Available generators" section of the
/// help, each an indented name followed by a parenthesised description with its
/// options indented further beneath.
fn parse_generators(help: &str) -> HashSet<String> {
    let mut names = HashSet::new();
    for line in help.split('\n') {
        let Some(rest) = line.strip_prefix("  ") else {
            continue;
        };
        let end = rest
            .find(|c: char| !matches!(c, 'a'..='z' | '_' | '0'..='9'))
            .unwrap_or(rest.len());
        if end > 0 && rest[end..].starts_with(" (") {
            names.insert(rest[..end].to_string());
        }
    }
    names
}

/// Returns the generator names the installed thrift offers, probed once.
///
/// A thrift that cannot be run, or whose help cannot be parsed, gives an empty
/// set, and every caller treats that as "cannot tell", letting the run proceed
/// so the compiler reports on its own terms. The help goes to stdout and the exit
/// is non-zero, so only the output is read.
pub fn thrift_generators() -> &'static HashSet<String> {
    static NAMES: OnceLock<HashSet<String>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let Some(path) = look_path("thrift") else {
            return HashSet::new();
        };
        let Ok(out) = Command::new(path).arg("--help").output() else {
            return HashSet::new();
        };
        let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&out.stderr));
        parse_generators(&text)
    })
}

/// Returns the installed generators sorted, for a message that has to list them.
pub fn thrift_generator_names() -> Vec<String> {
    let mut out: Vec<String> = thrift_generators().iter().cloned().collect();
    out.sort();
    out
}
