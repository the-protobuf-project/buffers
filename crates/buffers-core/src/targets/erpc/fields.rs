//! The type of a field in eRPC, its annotations and its comment.

use super::Run;
use super::names::qualified;
use crate::emit::Buf;
use crate::graph::{Field, Kind};

/// Writes a comment that erpcgen copies into the code. `*/` would end the comment it
/// becomes in C and Java.
pub(super) fn doc(b: &mut Buf, text: &str) {
    b.doc("///", &text.replace("*/", "* /"));
}

/// The name of the struct of one entry of a map.
pub(super) fn entry(f: &Field) -> String {
    format!("{}_entry", qualified(&f.node))
}

/// The type of one value of a field that is no map.
fn value(f: &Field) -> String {
    match f.kind {
        Kind::Double => "double".into(),
        Kind::Float => "float".into(),
        Kind::Int32 | Kind::Sint32 | Kind::Sfixed32 => "int32".into(),
        Kind::Int64 | Kind::Sint64 | Kind::Sfixed64 => "int64".into(),
        Kind::Uint32 | Kind::Fixed32 => "uint32".into(),
        Kind::Uint64 | Kind::Fixed64 => "uint64".into(),
        Kind::Bool => "bool".into(),
        Kind::String => "string".into(),
        Kind::Bytes => "binary".into(),
        Kind::Enum => qualified(&f.enum_name),
        Kind::Message | Kind::Map => qualified(&f.message),
    }
}

/// The `@max_length` of a list, a string or bytes, or nothing without a bound.
fn bound(n: u32) -> String {
    if n == 0 {
        String::new()
    } else {
        format!(" @max_length({n})")
    }
}

impl Run<'_> {
    /// The line of a field under this name, without a semicolon.
    pub(super) fn member_line(&self, f: &Field, name: &str) -> String {
        let one = if f.kind == Kind::Map {
            entry(f)
        } else {
            value(f)
        };
        if f.kind == Kind::Map || f.repeated {
            return if f.fixed_len > 0 {
                format!("{one}[{}] {name}", f.fixed_len)
            } else {
                format!("list<{one}> {name}{}", bound(f.max_len))
            };
        }
        match f.kind {
            Kind::String | Kind::Bytes => {
                let most = bound(if f.fixed_len > 0 {
                    f.fixed_len
                } else {
                    f.max_len
                });
                format!("{one} {name}{most}")
            }
            // Not `@nullable`: on a struct it crashes the generated C and is ignored by the
            // generated Python, and the Java runtime writes its flag in four bytes where
            // the others read one. An optional number or string has a bool beside it.
            Kind::Message if f.optional => format!("list<{one}> {name} @max_length(1)"),
            _ => format!("{one} {name}"),
        }
    }
}
