//! What the target emits and where it goes: the declarations that survive the
//! skip and target filters, flattened for a format with no nesting, and the
//! helpers every renderer shares.

use super::run::Run;
use crate::diag::Diagnostic;
use crate::graph::{Enum, Field, File, Message, Oneof, Schema, Service, allows};
use crate::provenance::{Comment, render};

/// The name Thrift is selected by in a target allow-list.
const TARGET: &str = "thrift";

/// Whether a target allow-list admits this target.
pub(super) fn admits(list: &[String]) -> bool {
    allows(list, TARGET)
}

/// Every message a file declares, nested ones included. Map entry messages are
/// dropped: Thrift has a real map.
pub(super) fn flatten_messages<'a>(s: &'a Schema, f: &File) -> Vec<&'a Message> {
    let mut out = Vec::new();
    walk_messages(s, &f.messages, &mut out);
    out
}

/// Collects the surviving messages of a list, depth first.
fn walk_messages<'a>(s: &'a Schema, names: &[String], out: &mut Vec<&'a Message>) {
    for m in names.iter().filter_map(|n| s.message(n)) {
        if !m.skip && !m.is_map_entry && admits(&m.targets) {
            out.push(m);
        }
        walk_messages(s, &m.nested, out);
    }
}

/// Every enum a file declares, nested ones included, since each becomes a
/// top-level declaration.
pub(super) fn flatten_enums<'a>(s: &'a Schema, f: &File) -> Vec<&'a Enum> {
    let mut out: Vec<&Enum> = f
        .enums
        .iter()
        .filter_map(|n| s.enum_(n))
        .filter(|e| !e.skip)
        .collect();
    walk_enums(s, &f.messages, &mut out);
    out
}

/// Collects the enums nested in a list of messages, depth first.
fn walk_enums<'a>(s: &'a Schema, names: &[String], out: &mut Vec<&'a Enum>) {
    for m in names.iter().filter_map(|n| s.message(n)) {
        out.extend(
            m.enums
                .iter()
                .filter_map(|n| s.enum_(n))
                .filter(|e| !e.skip),
        );
        walk_enums(s, &m.nested, out);
    }
}

/// The services this target renders.
pub(super) fn emittable_services(f: &File) -> Vec<&Service> {
    f.services
        .iter()
        .filter(|s| !s.skip && admits(&s.targets))
        .collect()
}

/// The oneofs of a message that become a union type: not skipped and with at
/// least two surviving arms. A one-armed oneof is rendered inline.
pub(super) fn live_oneofs(m: &Message) -> Vec<&Oneof> {
    m.oneofs
        .iter()
        .filter(|one| !one.skip && live_arms(m, one).len() >= 2)
        .collect()
}

/// A oneof's surviving arms in proto field number order.
pub(super) fn live_arms<'a>(m: &'a Message, one: &Oneof) -> Vec<&'a Field> {
    let mut arms: Vec<&Field> = one
        .fields
        .iter()
        .filter_map(|n| m.fields.iter().find(|f| f.node == *n))
        .filter(|f| !f.skip && admits(&f.targets))
        .collect();
    arms.sort_by_key(|f| f.number);
    arms
}

/// The path and package of the file declaring a named message or enum.
pub(super) fn owner_of<'a>(s: &'a Schema, full_name: &str) -> Option<(&'a str, &'a str)> {
    if let Some(m) = s.message(full_name) {
        let (p, k) = s
            .file_of_message(m)
            .map_or((&m.file, &m.package), |f| (&f.path, &f.package));
        return Some((p.as_str(), k.as_str()));
    }
    let e = s.enum_(full_name)?;
    let (p, k) = s
        .file_of_enum(e)
        .map_or((&e.file, &e.package), |f| (&f.path, &f.package));
    Some((p.as_str(), k.as_str()))
}

/// Maps a proto path onto its .thrift sibling.
pub(super) fn thrift_path(proto_path: &str) -> String {
    let stem = &proto_path[..proto_path.len() - ext(proto_path).len()];
    format!("{stem}.thrift")
}

/// The extension of a path as Go's `path.Ext` finds it: from the last dot after
/// the last slash, or nothing.
pub(super) fn ext(path: &str) -> &str {
    for (i, c) in path.char_indices().rev() {
        match c {
            '/' => break,
            '.' => return &path[i..],
            _ => {}
        }
    }
    ""
}

impl Run<'_> {
    /// Records a diagnostic if there is one, so a projection's result can be
    /// passed straight in.
    pub(super) fn collect(&mut self, d: Option<Diagnostic>) {
        self.diags.extend(d);
    }

    /// The file header, naming the .proto the schema came from. The ledger note
    /// is replaced: a Thrift field id is the proto field number.
    pub(super) fn banner(&self, proto_path: &str) -> String {
        let mut info = self.info.clone();
        info.source = proto_path.to_string();
        info.no_ledger = true;
        info.notes.push(
            "field ids are the proto field numbers; Thrift numbers fields the way proto does"
                .to_string(),
        );
        render(Comment::Hash, &info)
    }
}
