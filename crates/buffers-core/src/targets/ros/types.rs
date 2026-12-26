//! Field types: the ROS spelling of a proto kind, with any array or length bound.

use super::Run;
use super::names::{diag, qualify};
use crate::diag::{Diagnostic, Rule};
use crate::graph::{Field, Kind, is_null_value};
use crate::options::IntWidth;

/// The ROS spelling of a proto scalar kind, or None when the kind is not one.
pub(super) fn scalar(k: Kind) -> Option<&'static str> {
    Some(match k {
        Kind::Double => "float64",
        Kind::Float => "float32",
        Kind::Int32 | Kind::Sint32 | Kind::Sfixed32 => "int32",
        Kind::Uint32 | Kind::Fixed32 => "uint32",
        Kind::Int64 | Kind::Sint64 | Kind::Sfixed64 => "int64",
        Kind::Uint64 | Kind::Fixed64 => "uint64",
        Kind::Bool => "bool",
        _ => return None,
    })
}

/// The ROS integer type holding an enum's declared underlying width; the type
/// its constant block uses.
pub(super) fn width(w: IntWidth) -> &'static str {
    match w {
        IntWidth::Int8 => "int8",
        IntWidth::Uint8 => "uint8",
        IntWidth::Int16 => "int16",
        IntWidth::Uint16 => "uint16",
        IntWidth::Uint32 => "uint32",
        IntWidth::Int64 => "int64",
        IntWidth::Uint64 => "uint64",
        _ => "int32",
    }
}

impl Run<'_> {
    /// The ROS type for a field, including any array or length bound.
    pub(super) fn field_type(&self, f: &Field, from: &str) -> (String, Option<Diagnostic>) {
        if f.kind == Kind::Map {
            // A list of two-field messages is the only shape ROS has for a map.
            return (format!("{}[]", self.map_entry_name(f)), None);
        }
        let (mut base, d) = self.base_type(f, from);
        // A bound belongs to the type in ROS, so it is applied here.
        if f.kind == Kind::String && !f.repeated && f.max_len > 0 {
            base = format!("string<={}", f.max_len);
        }
        if !f.repeated {
            return (base, d);
        }
        if f.fixed_len > 0 {
            return (format!("{base}[{}]", f.fixed_len), d);
        }
        if f.max_len > 0 {
            return (format!("{base}[<={}]", f.max_len), d);
        }
        (format!("{base}[]"), d)
    }

    /// The element type, ignoring arrays and bounds.
    pub(super) fn base_type(&self, f: &Field, from: &str) -> (String, Option<Diagnostic>) {
        if let Some(got) = scalar(f.kind) {
            return (got.into(), None);
        }
        let plain = |s: &str| (s.to_string(), None);
        match f.kind {
            Kind::String => plain("string"),
            // ROS has no bytes type; uint8[] is the conventional stand-in.
            Kind::Bytes => plain("uint8[]"),
            // ROS has no null; std_msgs/Empty is its "no payload".
            Kind::Enum if is_null_value(f) => plain("std_msgs/Empty"),
            Kind::Enum => (qualify(&self.enum_ros_name(&f.enum_name), from), None),
            Kind::Message => self.message_type(f, from),
            k => {
                let message = format!("no ROS type for proto kind {k}");
                (String::new(), Some(diag(Rule::Target, f, message, "")))
            }
        }
    }
}
