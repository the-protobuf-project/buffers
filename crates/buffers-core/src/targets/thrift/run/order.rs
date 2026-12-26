//! What each declaration of a file needs declared before it, for the order the
//! file is written in.

use super::Run;
use crate::graph::{Field, File, Kind, Message, is_null_value, wrapper_kind};
use crate::targets::thrift::fieldid::fits_field_id;
use crate::targets::thrift::names::type_name;
use crate::targets::thrift::select::{admits, live_arms, live_oneofs, owner_of};
use crate::targets::thrift::union::union_type_name;
use crate::wellknown::WellKnown;

/// A stable order, pure.
mod sort;

/// One declaration, rendered, with the names of the declarations of the same file
/// it needs first.
pub(super) struct Chunk {
    /// The name the declaration has in the .thrift.
    pub(super) name: String,
    /// The names it holds.
    pub(super) deps: Vec<String>,
    /// The text, starting with the blank line that separates it.
    pub(super) text: String,
}

/// The text of the chunks in an order where what a declaration holds comes first
/// whenever it can.
pub(super) fn arrange(chunks: &[Chunk]) -> String {
    let deps: Vec<Vec<usize>> = chunks
        .iter()
        .map(|c| {
            c.deps
                .iter()
                .filter_map(|n| chunks.iter().position(|o| o.name == *n))
                .collect()
        })
        .collect();
    sort::order(&deps)
        .into_iter()
        .map(|i| chunks[i].text.as_str())
        .collect()
}

impl Run<'_> {
    /// The names, in this file, of the types a field holds.
    pub(super) fn held(&self, fl: &Field, f: &File) -> Vec<String> {
        let mut full: Vec<&str> = Vec::new();
        if fl.kind == Kind::Map {
            for part in [&fl.map_key, &fl.map_value].into_iter().flatten() {
                full.extend(named(part));
            }
        } else {
            full.extend(named(fl));
        }
        full.into_iter()
            .filter_map(|n| {
                let (path, package) = owner_of(self.schema, n)?;
                (path == f.path).then(|| type_name(n, package))
            })
            .collect()
    }

    /// What the union of a oneof holds: the types of its arms.
    pub(super) fn union_deps(
        &self,
        m: &Message,
        f: &File,
        one: &crate::graph::Oneof,
    ) -> Vec<String> {
        live_arms(m, one)
            .into_iter()
            .filter(|a| fits_field_id(a.number))
            .flat_map(|a| self.held(a, f))
            .collect()
    }

    /// What a struct holds: its ordinary fields, and the unions of its oneofs.
    pub(super) fn struct_deps(&self, m: &Message, f: &File) -> Vec<String> {
        let unions = live_oneofs(m);
        let mut out = Vec::new();
        for fl in &m.fields {
            if fl.skip || !admits(&fl.targets) || !fits_field_id(fl.number) {
                continue;
            }
            let one = fl.oneof.as_deref();
            if one.is_some_and(|n| unions.iter().any(|u| u.node == n)) {
                continue;
            }
            if one.is_some_and(|n| m.oneofs.iter().any(|o| o.node == n && o.skip)) {
                continue;
            }
            out.extend(self.held(fl, f));
        }
        out.extend(unions.iter().map(|u| union_type_name(m, u)));
        out
    }
}

/// The full name of the message or enum a field is spelt with, when it is spelt
/// with one: not for a scalar, a well-known substitute or a boxed scalar.
fn named(fl: &Field) -> Option<&str> {
    match fl.kind {
        Kind::Enum if !is_null_value(fl) => Some(fl.enum_name.as_str()),
        Kind::Message if wrapper_kind(fl.well_known).is_none() => match fl.well_known {
            WellKnown::Timestamp
            | WellKnown::Duration
            | WellKnown::Empty
            | WellKnown::Any
            | WellKnown::FieldMask
            | WellKnown::Struct
            | WellKnown::Value
            | WellKnown::ListValue => None,
            _ => Some(fl.message.as_str()),
        },
        _ => None,
    }
}
