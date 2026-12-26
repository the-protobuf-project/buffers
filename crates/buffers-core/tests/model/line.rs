//! One output line of the model dump: a kind word, then key=value tokens.
//! Strings are Go-quoted, booleans are true or false, numbers are decimal and
//! lists are `["a" "b"]`, as the Go dumper wrote them.

use buffers_core::diag::go_quote;
use std::fmt::{Display, Write};

/// A line being written.
pub struct Line(String);

impl Line {
    /// Starts a line with its kind word.
    pub fn new(kind: &str) -> Line {
        Line(kind.to_string())
    }

    /// Adds a string attribute, Go-quoted.
    pub fn s(mut self, key: &str, v: &str) -> Line {
        let _ = write!(self.0, " {key}={}", go_quote(v));
        self
    }

    /// Adds a numeric attribute in decimal.
    pub fn n(mut self, key: &str, v: impl Display) -> Line {
        let _ = write!(self.0, " {key}={v}");
        self
    }

    /// Adds a boolean attribute.
    pub fn t(mut self, key: &str, v: bool) -> Line {
        let _ = write!(self.0, " {key}={v}");
        self
    }

    /// Adds a list of strings, `[]` when empty.
    pub fn l<S: AsRef<str>>(mut self, key: &str, v: &[S]) -> Line {
        let items: Vec<String> = v.iter().map(|x| go_quote(x.as_ref())).collect();
        let _ = write!(self.0, " {key}=[{}]", items.join(" "));
        self
    }

    /// The finished line.
    pub fn done(self) -> String {
        self.0
    }
}
