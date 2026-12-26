//! Where a target's output goes.

use super::gopath::join;
use super::{Config, Entry};

impl Config {
    /// The directory an entry's schema is written to.
    pub fn out_dir(&self, e: &Entry) -> String {
        join(&[&self.out, e.out_dir()])
    }

    /// The directory an entry's compiled language output goes to.
    pub fn lang_dir(&self, e: &Entry, lang: &str) -> String {
        if !e.lang_out.is_empty() {
            return join(&[&self.out, &e.lang_out, lang]);
        }
        join(&[&self.out, &format!("{}-{lang}", e.target)])
    }

    /// The Go module root for an entry, preferring its own override.
    pub fn module_for<'a>(&'a self, e: &'a Entry) -> &'a str {
        if e.go_module.is_empty() {
            &self.go_module
        } else {
            &e.go_module
        }
    }
}

impl Entry {
    /// The entry's directory name, defaulting to the target's, which is what
    /// keeps two entries from colliding.
    pub(crate) fn out_dir(&self) -> &str {
        if self.out.is_empty() {
            &self.target
        } else {
            &self.out
        }
    }
}
