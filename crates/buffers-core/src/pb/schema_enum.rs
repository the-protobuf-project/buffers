//! buffers/v1/schema.proto: the enum and oneof options, and the two enums.

use kiln_abi::prost;

/// Shapes how one enum lands in each target.
#[derive(Clone, PartialEq, prost::Message)]
#[prost(prost_path = "::kiln_abi::prost")]
pub struct EnumOptions {
    /// Excludes the enum from every target.
    #[prost(bool, tag = "1")]
    pub skip: bool,
    /// The FlatBuffers underlying integer type, an [`IntWidth`]; defaults to 32 bits.
    #[prost(enumeration = "IntWidth", tag = "2")]
    pub underlying: i32,
    /// Emits FlatBuffers' `(bit_flags)`, so declared values are bit positions.
    #[prost(bool, tag = "3")]
    pub bit_flags: bool,
}

/// Pins one enumerant's slot.
#[derive(Clone, PartialEq, prost::Message)]
#[prost(prost_path = "::kiln_abi::prost")]
pub struct EnumValueOptions {
    /// Pins the 0-based, contiguous Cap'n Proto enumerant ordinal; leave unset.
    #[prost(int32, tag = "1")]
    pub ordinal: i32,
    /// Excludes the value; it still consumes its ordinal.
    #[prost(bool, tag = "2")]
    pub skip: bool,
}

/// Shapes how a oneof lands where the target has a union.
#[derive(Clone, PartialEq, prost::Message)]
#[prost(prost_path = "::kiln_abi::prost")]
pub struct OneofOptions {
    /// Names the generated FlatBuffers union type; defaults to message name plus oneof name.
    #[prost(string, tag = "1")]
    pub union_type: String,
    /// Excludes the oneof and every field in it.
    #[prost(bool, tag = "2")]
    pub skip: bool,
}

/// Whether a message is an evolvable record or a packed one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, prost::Enumeration)]
#[prost(prost_path = "::kiln_abi::prost")]
#[repr(i32)]
pub enum Layout {
    /// `LAYOUT_UNSPECIFIED = 0`: means `LAYOUT_TABLE`; never inferred from the shape.
    Unspecified = 0,
    /// `LAYOUT_TABLE = 1`: the evolvable, vtable-backed record.
    Table = 1,
    /// `LAYOUT_STRUCT = 2`: the packed, fixed-size record; only legal for fixed-width fields.
    Struct = 2,
}

/// A concrete integer width, used where a target requires one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, prost::Enumeration)]
#[prost(prost_path = "::kiln_abi::prost")]
#[repr(i32)]
pub enum IntWidth {
    /// `INT_WIDTH_UNSPECIFIED = 0`: defaults to `INT_WIDTH_INT32`.
    Unspecified = 0,
    /// `INT_WIDTH_INT8 = 1`: a signed byte.
    Int8 = 1,
    /// `INT_WIDTH_UINT8 = 2`: an unsigned byte.
    Uint8 = 2,
    /// `INT_WIDTH_INT16 = 3`: a signed 16-bit integer.
    Int16 = 3,
    /// `INT_WIDTH_UINT16 = 4`: an unsigned 16-bit integer.
    Uint16 = 4,
    /// `INT_WIDTH_INT32 = 5`: a signed 32-bit integer.
    Int32 = 5,
    /// `INT_WIDTH_UINT32 = 6`: an unsigned 32-bit integer.
    Uint32 = 6,
    /// `INT_WIDTH_INT64 = 7`: a signed 64-bit integer.
    Int64 = 7,
    /// `INT_WIDTH_UINT64 = 8`: an unsigned 64-bit integer.
    Uint64 = 8,
}
