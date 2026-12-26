//! The hand-written lock emitter: yaml.v3 with an indent of 2, byte for byte.
//!
//! The output shape is fixed: the header, then `version`, then `messages`,
//! `enums` and `services` when they are not empty. A list sits two columns in
//! from its key and a mapping inside a list item continues four columns in.
//! Only a string yaml.v3 would not read back as a string is quoted, and then in
//! double quotes; the 26 such words are `y`, `n`, `yes`, `no`, `on`, `off`,
//! `true`, `false` and `null` in their three case forms, and `~`.

use super::header::LOCK_HEADER;
use super::lock::Lock;
use std::fmt::Write;

/// The strings yaml.v3 writes in double quotes: the YAML 1.1 booleans, null and ~.
fn needs_quotes(s: &str) -> bool {
    const WORDS: [&str; 9] = ["y", "n", "yes", "no", "on", "off", "true", "false", "null"];
    if s == "~" {
        return true;
    }
    let lower = s.to_ascii_lowercase();
    if !WORDS.contains(&lower.as_str()) {
        return false;
    }
    // y and n have two forms (y, Y); the longer words have three: lower, Title, UPPER.
    let title: String = lower
        .chars()
        .enumerate()
        .map(|(i, c)| if i == 0 { c.to_ascii_uppercase() } else { c })
        .collect();
    s == lower || s == title || s == lower.to_ascii_uppercase()
}

/// True for a string made only of identifier characters and dots, which is all
/// a proto name can hold. Anything else is double-quoted so the file stays valid.
fn plain_safe(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
}

/// Appends a scalar string, quoted when it has to be.
fn scalar(out: &mut String, s: &str) {
    if needs_quotes(s) || !plain_safe(s) {
        out.push('"');
        for c in s.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                c => out.push(c),
            }
        }
        out.push('"');
    } else {
        out.push_str(s);
    }
}

impl Lock {
    /// Renders the ledger: the header, then the YAML.
    pub fn marshal(&self) -> String {
        let mut out = String::from(LOCK_HEADER);
        let _ = writeln!(out, "version: {}", self.version);
        if !self.messages.is_empty() {
            out.push_str("messages:\n");
            for m in &self.messages {
                out.push_str("  - message: ");
                scalar(&mut out, &m.node);
                list_head(&mut out, "fields", m.fields.is_empty());
                for f in &m.fields {
                    let _ = write!(
                        out,
                        "      - number: {}\n        ordinal: {}\n",
                        f.number, f.ordinal
                    );
                    if !f.name.is_empty() {
                        out.push_str("        name: ");
                        scalar(&mut out, &f.name);
                        out.push('\n');
                    }
                }
            }
        }
        if !self.enums.is_empty() {
            out.push_str("enums:\n");
            for e in &self.enums {
                out.push_str("  - enum: ");
                scalar(&mut out, &e.node);
                list_head(&mut out, "values", e.values.is_empty());
                for v in &e.values {
                    let _ = write!(
                        out,
                        "      - number: {}\n        ordinal: {}\n",
                        v.number, v.ordinal
                    );
                    if !v.name.is_empty() {
                        out.push_str("        name: ");
                        scalar(&mut out, &v.name);
                        out.push('\n');
                    }
                }
            }
        }
        if !self.services.is_empty() {
            out.push_str("services:\n");
            for s in &self.services {
                out.push_str("  - service: ");
                scalar(&mut out, &s.node);
                list_head(&mut out, "methods", s.methods.is_empty());
                for m in &s.methods {
                    out.push_str("      - name: ");
                    scalar(&mut out, &m.name);
                    let _ = write!(out, "\n        ordinal: {}\n", m.ordinal);
                }
            }
        }
        out
    }
}

/// Ends the item's first line and opens its list: `    key:` or `    key: []`.
fn list_head(out: &mut String, key: &str, empty: bool) {
    out.push('\n');
    out.push_str("    ");
    out.push_str(key);
    out.push_str(if empty { ": []\n" } else { ":\n" });
}
