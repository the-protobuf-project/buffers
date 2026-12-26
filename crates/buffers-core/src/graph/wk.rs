//! The well-known table seen from the graph: what a wrapper boxes, and which
//! enum field is `google.protobuf.NullValue`.

use super::{Field, Kind};
use crate::wellknown::{self, WellKnown, Wrapped};

/// The kind of the scalar a wrapper type boxes.
pub fn wrapped_kind(w: Wrapped) -> Kind {
    match w {
        Wrapped::Double => Kind::Double,
        Wrapped::Float => Kind::Float,
        Wrapped::Int64 => Kind::Int64,
        Wrapped::Uint64 => Kind::Uint64,
        Wrapped::Int32 => Kind::Int32,
        Wrapped::Uint32 => Kind::Uint32,
        Wrapped::Bool => Kind::Bool,
        Wrapped::String => Kind::String,
        Wrapped::Bytes => Kind::Bytes,
    }
}

/// The scalar kind a well-known wrapper message boxes, if it is one.
pub fn wrapper_kind(w: WellKnown) -> Option<Kind> {
    w.wrapper().map(wrapped_kind)
}

/// Whether the field is an enum field of `google.protobuf.NullValue`.
pub fn is_null_value(f: &Field) -> bool {
    wellknown::is_null_value(f.kind == Kind::Enum, &f.enum_name)
}
