//! The indented text builder.

use std::fmt;

/// Accumulates indented text. The default value is ready to use.
///
/// The indent is a count of levels, not of spaces, so a caller never needs to
/// know a target's indent width.
#[derive(Clone, Debug, Default)]
pub struct Buf {
    /// The rendered text.
    text: String,
    /// The current indent level, in units of `unit`.
    depth: usize,
    /// One indent level. Empty means two spaces.
    pub unit: String,
}

impl Buf {
    /// Returns an empty buffer with two-space indent.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns an empty buffer whose indent level is `unit`.
    pub fn with_unit(unit: &str) -> Self {
        Self {
            unit: unit.to_owned(),
            ..Self::default()
        }
    }

    /// Writes one line at the current depth. An empty string writes a bare
    /// newline, with no trailing whitespace.
    pub fn line(&mut self, s: &str) {
        if s.is_empty() {
            self.text.push('\n');
            return;
        }
        let unit = if self.unit.is_empty() {
            "  "
        } else {
            self.unit.as_str()
        };
        for _ in 0..self.depth {
            self.text.push_str(unit);
        }
        self.text.push_str(s);
        self.text.push('\n');
    }

    /// Writes one formatted line: `b.linef(format_args!("x {}", 1))`.
    pub fn linef(&mut self, args: fmt::Arguments<'_>) {
        self.line(&args.to_string());
    }

    /// Writes text with no indent and no added newline.
    pub fn raw(&mut self, s: &str) {
        self.text.push_str(s);
    }

    /// Increases the indent depth.
    pub fn indent(&mut self) {
        self.depth += 1;
    }

    /// Decreases the indent depth. Below zero it stays at zero: an unbalanced
    /// pair is a bug to find in the output, not a reason to stop the plugin.
    pub fn outdent(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    /// Writes `open`, runs `body` one level deeper, then writes `close`.
    pub fn block(&mut self, open: &str, close: &str, body: impl FnOnce(&mut Buf)) {
        self.line(open);
        self.indent();
        body(self);
        self.outdent();
        self.line(close);
    }

    /// Writes a doc comment, one line per source line, after `marker`. A blank
    /// line keeps the marker and drops the space. A blank description writes
    /// nothing.
    pub fn doc(&mut self, marker: &str, doc: &str) {
        if doc.trim().is_empty() {
            return;
        }
        for l in doc.split('\n') {
            if l.is_empty() {
                self.line(marker);
            } else {
                self.line(&format!("{marker} {l}"));
            }
        }
    }

    /// Returns the accumulated text.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Returns the text with exactly one newline at the end. An empty buffer
    /// gives a single newline.
    pub fn bytes(&self) -> Vec<u8> {
        let mut s = self.text.trim_end_matches('\n').to_owned();
        s.push('\n');
        s.into_bytes()
    }
}
