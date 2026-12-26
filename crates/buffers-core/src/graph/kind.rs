//! The type of a field at proto granularity, and the questions a target asks
//! about it before projecting it.
//!
//! The granularity is the point: a serialization schema must tell `int64` from
//! `uint64`, which a database may fold into one type. The predicates are
//! what a packed layout needs: is the kind fixed-width, a number, how wide, signed.

use std::fmt;

/// A proto field's type at proto granularity. A map field is [`Kind::Map`]; the
/// build unfolds its entry into a key and a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// `double`: 64-bit IEEE 754.
    Double,
    /// `float`: 32-bit IEEE 754.
    Float,
    /// A signed 32-bit varint.
    Int32,
    /// A signed 64-bit varint.
    Int64,
    /// An unsigned 32-bit varint.
    Uint32,
    /// An unsigned 64-bit varint.
    Uint64,
    /// A signed 32-bit zigzag varint.
    Sint32,
    /// A signed 64-bit zigzag varint.
    Sint64,
    /// An unsigned 32-bit value in four bytes.
    Fixed32,
    /// An unsigned 64-bit value in eight bytes.
    Fixed64,
    /// A signed 32-bit value in four bytes.
    Sfixed32,
    /// A signed 64-bit value in eight bytes.
    Sfixed64,
    /// A boolean.
    Bool,
    /// UTF-8 text with a length prefix.
    String,
    /// An opaque length-prefixed blob.
    Bytes,
    /// A proto enum, varint-encoded as an int32.
    Enum,
    /// A message; `Field::message` says which.
    Message,
    /// A proto map, unfolded into `map_key` and `map_value`.
    Map,
}

impl Kind {
    /// The kind of the `type` of an IR field. A group is a message; a name this
    /// does not know is a message, as in Go's `classifyKind`.
    pub fn from_ir(t: &str) -> Kind {
        match t {
            "double" => Kind::Double,
            "float" => Kind::Float,
            "int32" => Kind::Int32,
            "int64" => Kind::Int64,
            "uint32" => Kind::Uint32,
            "uint64" => Kind::Uint64,
            "sint32" => Kind::Sint32,
            "sint64" => Kind::Sint64,
            "fixed32" => Kind::Fixed32,
            "fixed64" => Kind::Fixed64,
            "sfixed32" => Kind::Sfixed32,
            "sfixed64" => Kind::Sfixed64,
            "bool" => Kind::Bool,
            "string" => Kind::String,
            "bytes" => Kind::Bytes,
            "enum" => Kind::Enum,
            _ => Kind::Message,
        }
    }

    /// The proto spelling of the kind, as a diagnostic names a field's type.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Double => "double",
            Kind::Float => "float",
            Kind::Int32 => "int32",
            Kind::Int64 => "int64",
            Kind::Uint32 => "uint32",
            Kind::Uint64 => "uint64",
            Kind::Sint32 => "sint32",
            Kind::Sint64 => "sint64",
            Kind::Fixed32 => "fixed32",
            Kind::Fixed64 => "fixed64",
            Kind::Sfixed32 => "sfixed32",
            Kind::Sfixed64 => "sfixed64",
            Kind::Bool => "bool",
            Kind::String => "string",
            Kind::Bytes => "bytes",
            Kind::Enum => "enum",
            Kind::Message => "message",
            Kind::Map => "map",
        }
    }

    /// Whether the kind is a fixed-width value with no indirection. Strings and
    /// bytes are not: both are variable-length.
    pub fn scalar(self) -> bool {
        self.numeric() || self == Kind::Bool
    }

    /// Whether the kind is a number in proto terms.
    pub fn numeric(self) -> bool {
        matches!(self, Kind::Double | Kind::Float) || self.integer()
    }

    /// Whether the kind is an integer of some width and signedness.
    pub fn integer(self) -> bool {
        matches!(
            self,
            Kind::Int32
                | Kind::Int64
                | Kind::Uint32
                | Kind::Uint64
                | Kind::Sint32
                | Kind::Sint64
                | Kind::Fixed32
                | Kind::Fixed64
                | Kind::Sfixed32
                | Kind::Sfixed64
        )
    }

    /// Whether an integer kind carries a sign; false for a kind that is not an integer.
    pub fn signed(self) -> bool {
        matches!(
            self,
            Kind::Int32
                | Kind::Int64
                | Kind::Sint32
                | Kind::Sint64
                | Kind::Sfixed32
                | Kind::Sfixed64
        )
    }

    /// The width of a numeric kind in bits (8 for a bool), or 0 for a kind
    /// that has no fixed width.
    pub fn bits(self) -> u32 {
        match self {
            Kind::Float
            | Kind::Int32
            | Kind::Uint32
            | Kind::Sint32
            | Kind::Fixed32
            | Kind::Sfixed32 => 32,
            Kind::Double
            | Kind::Int64
            | Kind::Uint64
            | Kind::Sint64
            | Kind::Fixed64
            | Kind::Sfixed64 => 64,
            Kind::Bool => 8,
            _ => 0,
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
