//! The Cap'n Proto type of a field.
//!
//! A Cap'n Proto enum is always 16 bits, with no way to declare otherwise, so
//! there is no width projection here; the enum renderer says so in a comment.

use super::names::type_name;
use super::run::Run;
use crate::diag::{Diagnostic, Rule};
use crate::graph::{Field, File, Kind, is_null_value};

/// The Cap'n Proto spelling of a proto scalar kind, if the kind is one.
pub(super) fn scalar(k: Kind) -> Option<&'static str> {
    Some(match k {
        Kind::Double => "Float64",
        Kind::Float => "Float32",
        Kind::Int32 | Kind::Sint32 | Kind::Sfixed32 => "Int32",
        Kind::Uint32 | Kind::Fixed32 => "UInt32",
        Kind::Int64 | Kind::Sint64 | Kind::Sfixed64 => "Int64",
        Kind::Uint64 | Kind::Fixed64 => "UInt64",
        Kind::Bool => "Bool",
        _ => return None,
    })
}

impl Run<'_> {
    /// The Cap'n Proto type for a field, and the problem projecting it found.
    pub fn field_type(&mut self, f: &Field, from: &File) -> (String, Option<Diagnostic>) {
        if f.kind == Kind::Map {
            return (format!("List({})", self.map_entry_name(f)), None);
        }
        let (base, diag) = self.base_type(f, from);
        if f.repeated {
            return (format!("List({base})"), diag);
        }
        (base, diag)
    }

    /// The element type, ignoring repeated-ness.
    pub fn base_type(&mut self, f: &Field, from: &File) -> (String, Option<Diagnostic>) {
        if let Some(got) = scalar(f.kind) {
            return (got.to_string(), None);
        }
        let name = |s: &str| (s.to_string(), None);
        match f.kind {
            Kind::String => name("Text"),
            Kind::Bytes => name("Data"),
            // Void is exactly "no value" and occupies no bits; as a union arm it
            // is how Cap'n Proto spells null.
            Kind::Enum if is_null_value(f) => name("Void"),
            Kind::Enum => (self.qualify(&f.enum_name, from), None),
            Kind::Message => self.message_type(f, from),
            _ => (
                String::new(),
                Some(Diagnostic {
                    rule: Rule::Target,
                    node: f.node.clone(),
                    message: format!("no Cap'n Proto type for proto kind {}", f.kind),
                    hint: String::new(),
                }),
            ),
        }
    }

    /// The generated entry struct's name for a map field.
    pub fn map_entry_name(&self, f: &Field) -> String {
        let owner = super::qualify::short_name(super::qualify::parent_of(&f.node));
        format!("{}{}Entry", type_name(owner), type_name(&f.name))
    }
}
