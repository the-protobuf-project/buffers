//! The one rule of Go's `protodesc` the Go tool met on every request and kiln
//! does not enforce: a field of a proto3 file may only depend on an open enum.
//!
//! Go's `validateMessageDeclarations` refused a file as soon as a message field
//! of a proto3 file had the type of a closed (proto2) enum, whatever the
//! cardinality: `optional`, `repeated` and oneof members all count; extensions
//! do not. It looked at the files in the order of the request, and in a file at
//! the fields of a message in declaration order before its nested messages,
//! the messages in declaration order; it stopped at the first field. It ran
//! after the Go import path rules and before every other refusal. Its text has
//! a no-break space after `proto:`, as protobuf-go writes it.
//!
//! kiln 0.4.4 accepts such a field (kiln issue #121). protoc and buf refuse the
//! file themselves, so only the plugin under kiln and the command line need this
//! module. It goes away when kiln refuses the file.

use crate::gopkg::Scope;
use kiln_abi::irv1;
use kiln_abi::plugin::Gen;
use std::collections::{HashMap, HashSet};

/// Refuses the request as Go's descriptor check did: the first field of a
/// proto3 file, in `scope`, whose type is a closed enum. The text is the one of
/// Go's error, without the prefix the caller adds.
pub fn check(g: &Gen, scope: Scope) -> Result<(), String> {
    let mut closed = HashMap::new();
    for fd in g.files() {
        if let Some(f) = file(g, fd.name())? {
            enums(&f.enums, &f.messages, &mut closed);
        }
    }
    for name in order(g, scope)? {
        let Some(f) = file(g, &name)? else { continue };
        if f.syntax != "proto3" {
            continue;
        }
        if let Some(field) = first(&f.messages, &closed) {
            return Err(format!(
                "invalid FileDescriptorProto {}: proto:\u{a0}message field {} using proto3 semantics may only depend on open enums",
                crate::diag::go_quote(&name),
                crate::diag::go_quote(field)
            ));
        }
    }
    Ok(())
}

/// The graph of a file, or None when kiln sent none.
fn file<'a>(g: &'a Gen, name: &str) -> Result<Option<&'a irv1::File>, String> {
    g.ir_file(name).map_err(|e| e.to_string())
}

/// Records which enums are closed, by full name, nested ones included.
fn enums(list: &[irv1::Enum], messages: &[irv1::Message], out: &mut HashMap<String, bool>) {
    for e in list {
        out.insert(e.node.name.clone(), e.closed);
    }
    for m in messages {
        enums(&m.enums, &m.messages, out);
    }
}

/// The first field, in Go's order, whose type is a closed enum.
fn first<'a>(messages: &'a [irv1::Message], closed: &HashMap<String, bool>) -> Option<&'a str> {
    for m in messages {
        let hit = m
            .fields
            .iter()
            .find(|f| f.type_ == "enum" && closed.get(&f.type_name).copied().unwrap_or(false));
        if let Some(f) = hit {
            return Some(&f.node.name);
        }
        if let Some(name) = first(&m.messages, closed) {
            return Some(name);
        }
    }
    None
}

/// The files in the order the rules look: every file as given, or the files to
/// generate and what they import, each after its imports.
fn order(g: &Gen, scope: Scope) -> Result<Vec<String>, String> {
    let to_generate = g.files_to_generate();
    if scope == Scope::Request || to_generate.is_empty() {
        return Ok(g.files().iter().map(|f| f.name().to_owned()).collect());
    }
    let (mut seen, mut out) = (HashSet::new(), Vec::new());
    for fd in to_generate {
        walk(g, fd.name(), &mut seen, &mut out)?;
    }
    Ok(out)
}

/// Adds a file after its imports; a name the request lacks is left out.
fn walk(
    g: &Gen,
    name: &str,
    seen: &mut HashSet<String>,
    out: &mut Vec<String>,
) -> Result<(), String> {
    if seen.contains(name) || g.file(name).is_none() {
        return Ok(());
    }
    seen.insert(name.to_owned());
    if let Some(f) = file(g, name)? {
        for import in &f.imports {
            walk(g, &import.path, seen, out)?;
        }
    }
    out.push(name.to_owned());
    Ok(())
}
