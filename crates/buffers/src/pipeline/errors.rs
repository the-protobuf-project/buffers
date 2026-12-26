//! Turns kiln's problem report into the words of the compile error.
//!
//! The Go tool compiled with protocompile and printed its first problem as
//! `FILE:LINE:COL: message`. kiln prints `error[code]: message` and then
//! ` --> FILE:LINE:COL`; the first one becomes the same shape.

use super::edition::{literal_at, refusal};
use super::inputs::resolve;
use super::kiln::Failure;
use buffers_core::gopath;

/// One problem of kiln's report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The rule code, such as `proto::syntax`.
    pub code: String,
    /// What is wrong.
    pub message: String,
    /// The file, as kiln names it.
    pub file: String,
    /// The line and column, 1-based, when kiln gave a position.
    pub at: Option<(usize, usize)>,
}

/// The first problem that is an error, or None when the text has none.
pub fn first_error(said: &str) -> Option<Problem> {
    let mut lines = said.lines();
    while let Some(line) = lines.next() {
        let Some(rest) = line.strip_prefix("error[") else {
            continue;
        };
        let (code, message) = rest.split_once("]: ")?;
        let place = lines
            .next()
            .and_then(|l| l.trim_start().strip_prefix("--> "));
        let (file, at) = place.map_or((String::new(), None), split_place);
        return Some(Problem {
            code: code.into(),
            message: message.into(),
            file,
            at,
        });
    }
    None
}

/// Splits `FILE:LINE:COL`; a place without both numbers is a file alone.
fn split_place(place: &str) -> (String, Option<(usize, usize)>) {
    let mut parts = place.rsplitn(3, ':');
    let col = parts.next().and_then(|c| c.parse().ok());
    let line = parts.next().and_then(|l| l.parse().ok());
    match (line, col, parts.next()) {
        (Some(l), Some(c), Some(file)) => (file.to_string(), Some((l, c))),
        _ => (place.to_string(), None),
    }
}

/// The text between the double quotes that start at `at` in `source`.
fn quoted_at(source: &str, at: (usize, usize)) -> Option<String> {
    let line = source.lines().nth(at.0.checked_sub(1)?)?;
    let tail: String = line.chars().skip(at.1.checked_sub(1)?).collect();
    let inner = tail.strip_prefix(['"', '\''])?;
    Some(
        inner
            .chars()
            .take_while(|c| *c != '"' && *c != '\'')
            .collect(),
    )
}

/// What kiln says of an edition it does not know.
const UNRECOGNIZED_EDITION: &str = "unrecognized `edition` declaration value";

/// The year of an edition that kiln itself calls not yet fully supported.
fn unsupported_edition(message: &str) -> Option<&str> {
    let rest = message.strip_prefix("edition \"")?;
    let (year, tail) = rest.split_once('"')?;
    tail.starts_with(" not yet fully supported").then_some(year)
}

/// The path of kiln's `could not resolve path "NAME": not a directory`: an
/// import looked for under a root that is a file.
fn not_a_directory(message: &str) -> Option<&str> {
    let rest = message.strip_prefix("could not resolve path \"")?;
    rest.strip_suffix("\": not a directory")
}

/// The sentence of the compile error for a failed run of kiln. `roots` are the
/// import roots; `source` reads the text of a proto by its name.
pub fn describe(f: &Failure, roots: &[String], source: &dyn Fn(&str) -> Option<String>) -> String {
    let Some(p) = first_error(&f.said) else {
        let said = f.said.trim();
        let tail = if said.is_empty() {
            String::new()
        } else {
            format!(":\n{said}")
        };
        return format!("compile: kiln failed ({}){tail}", f.status);
    };
    let mut message = p.message.clone();
    if let Some(year) = unsupported_edition(&p.message) {
        message = refusal(year);
    }
    if p.code == "proto::syntax" && p.message == UNRECOGNIZED_EDITION {
        let value = p.at.and_then(|at| literal_at(&source(&p.file)?, at));
        message = value.map_or(message, |v| refusal(&v));
    }
    if p.code == "proto::unresolved-import" {
        let name = p.at.and_then(|at| quoted_at(&source(&p.file)?, at));
        if let Some(name) = name {
            let last = roots.last().map_or("", String::as_str);
            message = format!(
                "open {}: no such file or directory",
                gopath::join(&[last, &name])
            );
        }
    }
    if p.code == "proto::import"
        && let Some(name) = not_a_directory(&p.message)
        && let Err(said) = resolve(roots, name)
    {
        message = said;
    }
    match p.at {
        Some((l, c)) => format!("compile: {}:{l}:{c}: {message}", p.file),
        None if p.file.is_empty() => format!("compile: {message}"),
        None => format!("compile: {}: {message}", p.file),
    }
}
