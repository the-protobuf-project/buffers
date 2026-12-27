//! Messages that would hold themselves, and messages that hold a callback.
//!
//! A C struct cannot hold itself by value. nanopb breaks such a cycle by turning
//! every field of one message into a callback, the plain integers too. Naming the
//! one field that closes the cycle leaves the others as they are.

use super::Run;
use super::problem::Problem;
use crate::graph::{Field, File, Message};
use std::collections::{BTreeMap, BTreeSet};

/// The message a field holds, a map's value included.
fn held(f: &Field) -> &str {
    &f.map_value.as_deref().unwrap_or(f).message
}

impl Run<'_> {
    /// Whether the field is a callback, or is left out of the struct, so that the
    /// struct does not hold its message by value.
    fn by_value(&self, m: &Message, f: &Field) -> bool {
        match self.shape(m, f).problem {
            None => !self.left_out(m, f),
            Some(p) => matches!(p, Problem::LooseEntry(_)),
        }
    }

    /// The fields that close a cycle of messages holding each other by value.
    pub(super) fn find_cycles(&self, files: &[&File]) -> BTreeSet<String> {
        let mut cut = BTreeSet::new();
        let mut open = BTreeMap::new();
        for file in files {
            for (m, _) in self.messages(file) {
                self.visit(m, &mut open, &mut cut);
            }
        }
        cut
    }

    /// Walks what a message holds. `open` says of each message met whether the
    /// walk is still inside it.
    fn visit(&self, m: &Message, open: &mut BTreeMap<String, bool>, cut: &mut BTreeSet<String>) {
        if open.contains_key(&m.node) {
            return;
        }
        open.insert(m.node.clone(), true);
        for f in m.fields.iter().filter(|f| self.by_value(m, f)) {
            let name = held(f);
            if open.get(name) == Some(&true) {
                cut.insert(f.node.clone());
            } else if let Some(next) = self.schema.message(name) {
                self.visit(next, open, cut);
            }
        }
        open.insert(m.node.clone(), false);
    }

    /// The first field that is a callback in the struct of the message, or in a
    /// struct it holds by value.
    pub(super) fn callback_in(&self, message: &str) -> Option<String> {
        let m = self.schema.message(message)?;
        for f in &m.fields {
            match self.shape(m, f).problem {
                Some(p) if p.callback() => return Some(f.node.clone()),
                _ if !self.by_value(m, f) => {}
                _ => {
                    if let Some(found) = self.callback_in(held(f)) {
                        return Some(found);
                    }
                }
            }
        }
        None
    }
}
