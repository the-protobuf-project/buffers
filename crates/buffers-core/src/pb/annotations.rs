//! buffers/v1/annotations.proto: the numbers of its extensions.

/// `(buffers.v1.file)`: the per-file names each target needs.
pub const FILE: i32 = 53000;
/// `(buffers.v1.message)`: table or struct, Cap'n Proto ID and targets of a message.
pub const MESSAGE: i32 = 53001;
/// `(buffers.v1.field)`: ordinal, ROS bounds and default, FlatBuffers attributes of a field.
pub const FIELD: i32 = 53002;
/// `(buffers.v1.enumeration)`: underlying width and bitmask flag of an enum.
pub const ENUMERATION: i32 = 53003;
/// `(buffers.v1.enum_value)`: the Cap'n Proto ordinal of an enum value.
pub const ENUM_VALUE: i32 = 53004;
/// `(buffers.v1.oneof)`: the union a oneof becomes.
pub const ONEOF: i32 = 53005;
/// `(buffers.v1.service)`: whether an interface and ROS services are emitted.
pub const SERVICE: i32 = 53006;
/// `(buffers.v1.method)`: ordinal, transport and topic name of a method.
pub const METHOD: i32 = 53007;
