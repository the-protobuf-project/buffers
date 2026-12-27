//! Which files the C code needs, which of their imports, and what is left out.

use super::Run;
use crate::graph::{Field, File, Message, allows as admits};
use std::collections::{BTreeMap, BTreeSet};

/// The imports nanopb itself always leaves out of a header.
const ALWAYS_OUT: [&str; 2] = ["google/protobuf/descriptor.proto", "nanopb.proto"];

/// Whether a target allow-list admits nanopb; an empty list admits everything.
pub(super) fn allows(list: &[String]) -> bool {
    admits(list, "nanopb")
}

/// Whether the message is left out of the C code.
fn hidden(m: &Message) -> bool {
    m.skip || !allows(&m.targets)
}

/// The full names of the types a field refers to, a map's value included.
pub(super) fn types_of(f: &Field) -> impl Iterator<Item = &str> {
    let half = f.map_value.as_deref().unwrap_or(f);
    [half.message.as_str(), half.enum_name.as_str()]
        .into_iter()
        .filter(|n| !n.is_empty())
}

impl<'a> Run<'a> {
    /// Every message a file declares, nested ones and map entries included, and
    /// whether each is left out of the C code.
    pub(super) fn messages(&self, f: &File) -> Vec<(&'a Message, bool)> {
        let schema = self.schema;
        let mut out = Vec::new();
        let mut todo: Vec<&str> = f.messages.iter().rev().map(String::as_str).collect();
        while let Some(m) = todo.pop().and_then(|n| schema.message(n)) {
            out.push((m, hidden(m)));
            todo.extend(m.nested.iter().rev().map(String::as_str));
        }
        out
    }

    /// Whether the C code declares no type of this name: a message that is left
    /// out, or an enum nested in one, which nanopb leaves out with it.
    pub(super) fn type_hidden(&self, name: &str) -> bool {
        if let Some(m) = self.schema.message(name) {
            return hidden(m);
        }
        name.rsplit_once('.')
            .and_then(|(parent, _)| self.schema.message(parent))
            .is_some_and(hidden)
    }

    /// Whether the oneof a field is an arm of is left out.
    fn oneof_hidden(&self, m: &Message, f: &Field) -> bool {
        let of = f.oneof.as_deref();
        of.is_some_and(|n| m.oneofs.iter().any(|o| o.node == n && o.skip))
    }

    /// Whether the schema leaves the field out of nanopb.
    pub(super) fn left_out(&self, m: &Message, f: &Field) -> bool {
        f.skip || !allows(&f.targets) || self.oneof_hidden(m, f)
    }

    /// The path of the file that declares a type.
    fn owner(&self, name: &str) -> Option<&'a str> {
        let schema = self.schema;
        let message = schema.message(name).map(|m| m.file.as_str());
        message.or_else(|| schema.enum_(name).map(|e| e.file.as_str()))
    }

    /// The files that declare a type which the C code of `f` uses.
    fn used(&self, f: &File) -> BTreeSet<&'a str> {
        let mut out = BTreeSet::new();
        for (m, _) in self.messages(f).into_iter().filter(|(_, gone)| !gone) {
            for field in m.fields.iter().filter(|x| !self.left_out(m, x)) {
                let live = types_of(field).filter(|n| !self.type_hidden(n));
                out.extend(live.filter_map(|n| self.owner(n)));
            }
        }
        out
    }

    /// Whether a file, or one it imports publicly, is among `used`.
    fn reaches(&self, path: &str, used: &BTreeSet<&str>) -> bool {
        let (mut seen, mut todo) = (BTreeSet::new(), vec![path]);
        while let Some(p) = todo.pop() {
            if used.contains(p) {
                return true;
            }
            if let (true, Some(f)) = (seen.insert(p), self.schema.file(p)) {
                let public = f.dependencies.iter().filter(|d| d.public);
                todo.extend(public.map(|d| d.path.as_str()));
            }
        }
        false
    }

    /// The imports of a file, split into those whose header the C code includes
    /// and those it does not. A public import stays: whoever imports this file may
    /// rely on it.
    pub(super) fn split_imports<'f>(&self, f: &'f File) -> (Vec<&'f str>, Vec<&'f str>) {
        let used = self.used(f);
        f.dependencies
            .iter()
            .filter(|d| !ALWAYS_OUT.contains(&d.path.as_str()))
            .map(|d| (d.path.as_str(), d.public))
            .fold((Vec::new(), Vec::new()), |mut out, (path, public)| {
                if public || self.reaches(path, &used) {
                    out.0.push(path);
                } else {
                    out.1.push(path);
                }
                out
            })
    }

    /// The messages of the files to generate, and every message a field of theirs
    /// refers to, however far.
    pub(super) fn find_reached(&self) -> BTreeSet<String> {
        let schema = self.schema;
        let mut out = BTreeSet::new();
        let mut todo: Vec<&Message> = Vec::new();
        for f in &schema.files {
            todo.extend(self.messages(f).into_iter().map(|(m, _)| m));
        }
        while let Some(m) = todo.pop() {
            if out.insert(m.node.clone()) && !hidden(m) {
                let live = m.fields.iter().filter(|f| !self.left_out(m, f));
                todo.extend(live.flat_map(types_of).filter_map(|n| schema.message(n)));
            }
        }
        out
    }

    /// The files to write options for: the ones to generate, in the order of the
    /// request, then the ones their C code includes, by path.
    pub(super) fn needed_files(&self) -> Vec<&'a File> {
        let schema = self.schema;
        let asked: BTreeSet<&str> = schema.files.iter().map(|f| f.path.as_str()).collect();
        let mut more: BTreeMap<&str, &File> = BTreeMap::new();
        let mut todo: Vec<&File> = schema.files.iter().collect();
        while let Some(f) = todo.pop() {
            for path in self.split_imports(f).0 {
                if asked.contains(path) || more.contains_key(path) {
                    continue;
                }
                if let Some(next) = schema.file(path) {
                    more.insert(path, next);
                    todo.push(next);
                }
            }
        }
        schema.files.iter().chain(more.into_values()).collect()
    }
}
