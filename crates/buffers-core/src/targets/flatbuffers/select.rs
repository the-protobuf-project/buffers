//! What this target emits and in what order: the declarations that survive the
//! filters, and the dependency order a struct's inline layout requires.

use crate::graph::{Enum, File, Kind, Message, Schema, allows};
use crate::options::Layout;
use std::collections::{HashMap, HashSet};

/// The file's messages this target renders, nested ones flattened into
/// siblings, as FlatBuffers has no nesting.
pub(super) fn emittable<'a>(schema: &'a Schema, f: &File) -> Vec<&'a Message> {
    let mut out = Vec::new();
    walk(schema, &f.messages, &mut out);
    out
}

/// Depth-first, a message before its nested ones. A map entry is never emitted
/// as itself: a keyed replacement is synthesized per map field instead.
fn walk<'a>(schema: &'a Schema, names: &[String], out: &mut Vec<&'a Message>) {
    for m in names.iter().filter_map(|n| schema.message(n)) {
        if !m.skip && !m.is_map_entry && allows(&m.targets, "flatbuffers") {
            out.push(m);
        }
        walk(schema, &m.nested, out);
    }
}

/// The file's enums, nested ones included: the file's own first, then each
/// message's before those of the messages nested in it.
pub(super) fn emittable_enums<'a>(schema: &'a Schema, f: &File) -> Vec<&'a Enum> {
    let mut out = Vec::new();
    push_enums(schema, &f.enums, &mut out);
    walk_enums(schema, &f.messages, &mut out);
    out
}

/// Adds the named enums that are not skipped.
fn push_enums<'a>(schema: &'a Schema, names: &[String], out: &mut Vec<&'a Enum>) {
    out.extend(
        names
            .iter()
            .filter_map(|n| schema.enum_(n))
            .filter(|e| !e.skip),
    );
}

/// Adds the enums of each message, then of the ones nested in it.
fn walk_enums<'a>(schema: &'a Schema, names: &[String], out: &mut Vec<&'a Enum>) {
    for m in names.iter().filter_map(|n| schema.message(n)) {
        push_enums(schema, &m.enums, out);
        walk_enums(schema, &m.nested, out);
    }
}

/// Orders structs so that one is declared after every struct it embeds.
pub(super) fn topo_sort<'a>(structs: &[&'a Message]) -> Vec<&'a Message> {
    let index: HashMap<&str, &Message> = structs.iter().map(|m| (m.node.as_str(), *m)).collect();
    let mut out = Vec::new();
    let mut done = HashSet::new();
    for m in structs {
        visit(m, &index, &mut done, &mut out);
    }
    out
}

/// Visits a struct's embedded structs, then the struct.
fn visit<'a>(
    m: &'a Message,
    index: &HashMap<&str, &'a Message>,
    done: &mut HashSet<&'a str>,
    out: &mut Vec<&'a Message>,
) {
    if !done.insert(m.node.as_str()) {
        return;
    }
    for f in &m.fields {
        if f.kind != Kind::Message {
            continue;
        }
        if let Some(dep) = index.get(f.message.as_str()) {
            visit(dep, index, done, out);
        }
    }
    out.push(m);
}

/// Partitions messages into packed structs and evolvable tables.
pub(super) fn split<'a>(msgs: &[&'a Message]) -> (Vec<&'a Message>, Vec<&'a Message>) {
    msgs.iter().partition(|m| m.layout == Layout::Struct)
}

/// Maps a proto path onto its .fbs sibling.
pub(super) fn fbs_path(proto_path: &str) -> String {
    let base = proto_path.rsplit('/').next().unwrap_or(proto_path);
    let stem = match base.rfind('.') {
        Some(i) => &proto_path[..proto_path.len() - (base.len() - i)],
        None => proto_path,
    };
    format!("{stem}.fbs")
}
