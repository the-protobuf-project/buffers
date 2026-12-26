//! The FlatBuffers spelling of proto scalars, enum widths and field types.

use super::prelude::{PRELUDE_NAMESPACE, Prelude};
use super::run::Run;
use crate::diag::{Diagnostic, Rule};
use crate::graph::{Field, File, Kind, is_null_value};
use crate::options::IntWidth;

/// The FlatBuffers spelling of a proto scalar kind, or none when the kind is
/// not one.
pub(super) fn scalar(k: Kind) -> Option<&'static str> {
    Some(match k {
        Kind::Double => "double",
        Kind::Float => "float",
        Kind::Int32 | Kind::Sint32 | Kind::Sfixed32 => "int",
        Kind::Uint32 | Kind::Fixed32 => "uint",
        Kind::Int64 | Kind::Sint64 | Kind::Sfixed64 => "long",
        Kind::Uint64 | Kind::Fixed64 => "ulong",
        Kind::Bool => "bool",
        _ => return None,
    })
}

/// The FlatBuffers spelling of an enum's underlying integer type; an
/// unspecified width is proto's own int32.
pub(super) fn width(w: IntWidth) -> &'static str {
    match w {
        IntWidth::Int8 => "byte",
        IntWidth::Uint8 => "ubyte",
        IntWidth::Int16 => "short",
        IntWidth::Uint16 => "ushort",
        IntWidth::Uint32 => "uint",
        IntWidth::Int64 => "long",
        IntWidth::Uint64 => "ulong",
        _ => "int",
    }
}

impl Run<'_> {
    /// The FlatBuffers type of a field as it appears inside a table or struct,
    /// and any diagnostic the projection produced. A map is a vector of its
    /// entry tables, which keeps the lookup and not only the data. A oneof arm
    /// is never rendered as a field of its own: see the plan.
    pub fn field_type(&mut self, f: &Field, from: &File) -> (String, Option<Diagnostic>) {
        if f.kind == Kind::Map {
            return (format!("[{}]", self.map_entry_name(f)), None);
        }
        let (base, diag) = self.base_type(f, from);
        if f.repeated {
            return (format!("[{base}]"), diag);
        }
        (base, diag)
    }

    /// The element type, ignoring repeated-ness.
    pub fn base_type(&mut self, f: &Field, from: &File) -> (String, Option<Diagnostic>) {
        if let Some(got) = scalar(f.kind) {
            return (got.to_string(), None);
        }
        match f.kind {
            Kind::String => ("string".to_string(), None),
            // No bytes type: a vector of ubyte is the idiom.
            Kind::Bytes => ("[ubyte]".to_string(), None),
            Kind::Enum if is_null_value(f) => {
                // No null type: the empty table says "present, no payload".
                self.need_prelude(Prelude::Empty);
                (format!("{PRELUDE_NAMESPACE}.Empty"), None)
            }
            Kind::Enum => (self.qualify(&f.enum_name, from), None),
            Kind::Message => self.message_type(f, from),
            _ => (
                String::new(),
                Some(Diagnostic {
                    rule: Rule::Target,
                    node: f.node.clone(),
                    message: format!("no FlatBuffers type for proto kind {}", f.kind),
                    hint: String::new(),
                }),
            ),
        }
    }
}
