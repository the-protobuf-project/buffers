//! buffers/v1/schema.proto: the file, message and field options.

use super::schema_enum::Layout;
use kiln_abi::prost;

/// Per-file names each target needs and proto does not declare.
#[derive(Clone, PartialEq, prost::Message)]
#[prost(prost_path = "::kiln_abi::prost")]
pub struct FileOptions {
    /// The FlatBuffers `namespace` and Cap'n Proto `$Cxx.namespace`; defaults to the proto package.
    #[prost(string, tag = "1")]
    pub namespace: String,
    /// Pins the file's Cap'n Proto 64-bit ID; derived from the file path when unset.
    #[prost(int64, tag = "2")]
    pub capnp_id: i64,
    /// The ROS 2 package of the emitted .msg and .srv files.
    #[prost(string, tag = "3")]
    pub ros_package: String,
    /// The Kotlin or Java package Square Wire generates into.
    #[prost(string, tag = "4")]
    pub jvm_package: String,
    /// The FlatBuffers `file_identifier`: exactly 4 ASCII characters, or empty for none.
    #[prost(string, tag = "5")]
    pub file_id: String,
    /// The FlatBuffers `file_extension` for binary payloads, for example "bin".
    #[prost(string, tag = "6")]
    pub file_extension: String,
    /// Extra `include` lines for the emitted .fbs beyond those derived from imports.
    #[prost(string, repeated, tag = "7")]
    pub fbs_include: Vec<String>,
}

/// Shapes how one message lands in each target.
#[derive(Clone, PartialEq, prost::Message)]
#[prost(prost_path = "::kiln_abi::prost")]
pub struct MessageOptions {
    /// Excludes the message from every target; messages reachable only from it are kept.
    #[prost(bool, tag = "1")]
    pub skip: bool,
    /// The FlatBuffers table or struct choice, a [`Layout`].
    #[prost(enumeration = "Layout", tag = "2")]
    pub layout: i32,
    /// Pins this type's Cap'n Proto ID; derived from the file ID and name when unset.
    #[prost(int64, tag = "3")]
    pub capnp_id: i64,
    /// Restricts the message to the named targets; empty means every target.
    #[prost(string, repeated, tag = "4")]
    pub targets: Vec<String>,
    /// Overrides the ROS type name, which renames the emitted file too.
    #[prost(string, tag = "5")]
    pub ros_type: String,
    /// Emits FlatBuffers' `(original_order)` attribute, so flatc keeps the field order.
    #[prost(bool, tag = "6")]
    pub fbs_original_order: bool,
    /// Marks the message as the .fbs `root_type`; at most one per file.
    #[prost(bool, tag = "7")]
    pub fbs_root: bool,
}

/// Shapes how one field lands in each target.
#[derive(Clone, PartialEq, prost::Message)]
#[prost(prost_path = "::kiln_abi::prost")]
pub struct FieldOptions {
    /// Excludes the field from every target; it still consumes its ordinal.
    #[prost(bool, tag = "1")]
    pub skip: bool,
    /// Pins the 0-based target slot (FlatBuffers `id:`, Cap'n Proto `@N`); leave unset.
    #[prost(int32, tag = "2")]
    pub ordinal: i32,
    /// Marks the FlatBuffers `(key)` field; at most one per table.
    #[prost(bool, tag = "3")]
    pub key: bool,
    /// Emits FlatBuffers' `(shared)` on a string field.
    #[prost(bool, tag = "4")]
    pub shared: bool,
    /// Bounds a repeated field or string for ROS, as `T[<=N]` or `string<=N`.
    #[prost(int32, tag = "5")]
    pub max_len: i32,
    /// Makes a repeated field a ROS or FlatBuffers fixed-size array, `T[N]`.
    #[prost(int32, tag = "6")]
    pub fixed_len: i32,
    /// A literal default value for the ROS field.
    #[prost(string, tag = "7")]
    pub ros_default: String,
    /// Folds the fields naming the same group into a Cap'n Proto `group`.
    #[prost(string, tag = "8")]
    pub capnp_group: String,
    /// Restricts the field to the named targets.
    #[prost(string, repeated, tag = "9")]
    pub targets: Vec<String>,
}
