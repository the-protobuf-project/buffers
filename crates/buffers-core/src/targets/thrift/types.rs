//! Projects a proto type onto a Thrift one.
//!
//! Thrift has no unsigned integers and no 32-bit float; both gaps are about
//! interpretation rather than bits, so each carries a doc note, and the
//! sign change is also a diagnostic.

use super::run::Run;
use crate::diag::{Diagnostic, Rule};
use crate::graph::{Field, File, Kind, is_null_value, wrapper_kind};

use super::prelude::Prelude;

/// The Thrift spelling of a proto scalar kind and the note its projection
/// deserves in the doc comment; nothing when the kind is not a scalar.
pub fn scalar(k: Kind) -> Option<(&'static str, String)> {
    let none = String::new;
    Some(match k {
        Kind::Double => ("double", none()),
        Kind::Float => (
            "double",
            "proto `float`. Thrift has no 32-bit floating point type, so this widens to \
            a double: the value survives, the message grows four bytes."
                .to_string(),
        ),
        Kind::Int32 | Kind::Sint32 | Kind::Sfixed32 => ("i32", none()),
        Kind::Int64 | Kind::Sint64 | Kind::Sfixed64 => ("i64", none()),
        Kind::Uint32 | Kind::Fixed32 => (
            "i32",
            format!(
                "proto `{k}`. Thrift has no unsigned types; the 32 bits round-trip, \
            but a value above 2147483647 reads back negative."
            ),
        ),
        Kind::Uint64 | Kind::Fixed64 => (
            "i64",
            format!(
                "proto `{k}`. Thrift has no unsigned types; the 64 bits round-trip, \
            but a value above 9223372036854775807 reads back negative."
            ),
        ),
        Kind::Bool => ("bool", none()),
        _ => return None,
    })
}

/// The proto kind a field is actually projected as: the boxed scalar for a
/// wrapper message, the field's own kind otherwise.
pub fn effective_kind(f: &Field) -> Kind {
    wrapper_kind(f.well_known).unwrap_or(f.kind)
}

/// Whether a kind loses its sign interpretation in Thrift.
fn unsigned(k: Kind) -> bool {
    matches!(
        k,
        Kind::Uint32 | Kind::Fixed32 | Kind::Uint64 | Kind::Fixed64
    )
}

/// The Thrift type an unsigned proto kind lands on.
fn signed_of(k: Kind) -> &'static str {
    match k {
        Kind::Uint32 | Kind::Fixed32 => "i32",
        _ => "i64",
    }
}

/// Reports a sign reinterpretation, or nothing when there is none.
pub fn unsigned_diag(f: &Field) -> Option<Diagnostic> {
    let kind = effective_kind(f);
    if !unsigned(kind) {
        return None;
    }
    Some(Diagnostic {
        rule: Rule::Target,
        node: f.node.clone(),
        message: format!(
            "{kind} has no Thrift equivalent; it is emitted as {}, which reinterprets \
             every value above the signed maximum as negative",
            signed_of(kind)
        ),
        hint:
            "use the signed proto type if the values fit it, so the reinterpretation is at least \
               declared on both sides"
                .to_string(),
    })
}

/// The doc-comment notes a field's projection deserves: the sign or width
/// caveat, and the AIP behavior Thrift declines to enforce.
pub fn notes(f: &Field) -> Vec<String> {
    let mut out = Vec::new();
    if let Some((_, note)) = scalar(effective_kind(f)).filter(|(_, n)| !n.is_empty()) {
        out.push(note);
    }
    if f.required() {
        out.push(
            "REQUIRED (AIP-203). Not emitted as Thrift `required`, which can never \
             later be relaxed; enforcement stays with the service."
                .to_string(),
        );
    }
    out
}

impl Run<'_> {
    /// The Thrift type for a field, including its container, and the diagnostic
    /// the projection raised. An empty type means the field cannot be emitted.
    pub(super) fn field_type(&mut self, f: &Field, from: &File) -> (String, Option<Diagnostic>) {
        if f.kind == Kind::Map {
            let (Some(k), Some(v)) = (f.map_key.as_deref(), f.map_value.as_deref()) else {
                return (String::new(), None);
            };
            let (key, diag) = self.base_type(k, from);
            if diag.is_some() {
                return (String::new(), diag);
            }
            let (val, diag) = self.base_type(v, from);
            return (format!("map<{key}, {val}>"), diag);
        }
        let (base, diag) = self.base_type(f, from);
        if f.repeated {
            return (format!("list<{base}>"), diag);
        }
        (base, diag)
    }

    /// The element type, ignoring repeated-ness.
    fn base_type(&mut self, f: &Field, from: &File) -> (String, Option<Diagnostic>) {
        if let Some((got, _)) = scalar(f.kind) {
            return (got.to_string(), unsigned_diag(f));
        }
        match f.kind {
            Kind::String => ("string".to_string(), None),
            Kind::Bytes => ("binary".to_string(), None),
            Kind::Enum if is_null_value(f) => {
                // No null type: the empty struct carries presence and nothing else.
                self.need_prelude(Prelude::Empty);
                (self.prelude_ref("Empty"), None)
            }
            Kind::Enum => (self.qualify(&f.enum_name, from), None),
            Kind::Message => self.message_type(f, from),
            other => (
                String::new(),
                Some(Diagnostic {
                    rule: Rule::Target,
                    node: f.node.clone(),
                    message: format!("no Thrift type for proto kind {other}"),
                    hint: String::new(),
                }),
            ),
        }
    }
}
