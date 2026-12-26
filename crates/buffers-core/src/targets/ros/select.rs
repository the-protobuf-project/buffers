//! What the target emits: which declarations survive the skip and target
//! filters, flattened for a format that has no nesting, and where they go.

use super::Run;
use crate::emit::Buf;
use crate::graph::{Enum, Field, File, Message, Oneof, Schema, allows as admits};
use crate::provenance::{self, Comment};

/// Whether a target allow-list admits ROS; an empty list admits everything.
pub(super) fn allows(list: &[String]) -> bool {
    admits(list, "ros")
}

/// Adds the messages of `names` and what they nest, in declaration order.
fn walk_messages<'a>(schema: &'a Schema, names: &[String], out: &mut Vec<&'a Message>) {
    for m in names.iter().filter_map(|n| schema.message(n)) {
        if !m.skip && !m.is_map_entry && allows(&m.targets) {
            out.push(m);
        }
        walk_messages(schema, &m.nested, out);
    }
}

/// Adds the enums of the messages of `names` and of what they nest.
fn walk_enums<'a>(schema: &'a Schema, names: &[String], out: &mut Vec<&'a Enum>) {
    for m in names.iter().filter_map(|n| schema.message(n)) {
        out.extend(
            m.enums
                .iter()
                .filter_map(|n| schema.enum_(n))
                .filter(|e| !e.skip),
        );
        walk_enums(schema, &m.nested, out);
    }
}

/// A doc comment's first line, for a one-line summary.
pub(super) fn first_line(doc: &str) -> &str {
    doc.split('\n').next().unwrap_or(doc)
}

/// The text of a finished buffer with exactly one newline at the end.
pub(super) fn finish(b: &Buf) -> String {
    let mut s = b.as_str().trim_end_matches('\n').to_owned();
    s.push('\n');
    s
}

/// Go's `path.Join` of non-empty elements: joined with a slash and cleaned.
fn join(parts: &[&str]) -> String {
    let joined = parts
        .iter()
        .filter(|p| !p.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("/");
    if joined.is_empty() {
        return String::new();
    }
    let rooted = joined.starts_with('/');
    let mut out: Vec<&str> = Vec::new();
    for seg in joined.split('/') {
        match seg {
            "" | "." => {}
            ".." if matches!(out.last(), Some(&l) if l != "..") => {
                out.pop();
            }
            ".." if rooted => {}
            s => out.push(s),
        }
    }
    let text = out.join("/");
    match (rooted, text.is_empty()) {
        (true, _) => format!("/{text}"),
        (false, true) => ".".into(),
        (false, false) => text,
    }
}

/// The place of a `.msg` in the layout a colcon build expects.
pub(super) fn msg_path(pkg: &str, type_name: &str) -> String {
    join(&[pkg, "msg", &format!("{type_name}.msg")])
}

/// The place of a `.srv` in the layout a colcon build expects.
pub(super) fn srv_path(pkg: &str, name: &str) -> String {
    join(&[pkg, "srv", &format!("{name}.srv")])
}

impl<'a> Run<'a> {
    /// Every message a file declares, nested ones included: ROS has no nested
    /// types, so a nested proto message becomes its own file.
    pub(super) fn flatten_messages(&self, f: &File) -> Vec<&'a Message> {
        let mut out = Vec::new();
        walk_messages(self.schema, &f.messages, &mut out);
        out
    }

    /// Every enum a file declares, nested ones included, since each becomes its
    /// own file.
    pub(super) fn flatten_enums(&self, f: &File) -> Vec<&'a Enum> {
        let schema = self.schema;
        let mut out: Vec<&Enum> = f
            .enums
            .iter()
            .filter_map(|n| schema.enum_(n))
            .filter(|e| !e.skip)
            .collect();
        walk_enums(schema, &f.messages, &mut out);
        out
    }

    /// A oneof's surviving arms in ordinal order.
    pub(super) fn live_arms<'m>(&self, m: &'m Message, one: &Oneof) -> Vec<&'m Field> {
        let mut arms: Vec<&Field> = one
            .fields
            .iter()
            .filter_map(|n| m.fields.iter().find(|f| &f.node == n))
            .filter(|f| !f.skip && allows(&f.targets))
            .collect();
        arms.sort_by_key(|f| f.ordinal);
        arms
    }

    /// The file header, naming the .proto the schema came from, not the output path.
    pub(super) fn banner(&self, proto_path: &str) -> String {
        let mut info = self.info.clone();
        info.source = proto_path.to_string();
        provenance::render(Comment::Hash, &info)
    }
}
