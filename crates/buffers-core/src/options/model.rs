//! The annotation model: what the walk reads of each node, in plain values.
//!
//! The empty value of a field means "derive it", not "emit nothing", and an
//! absent option gives the empty value of every field. Nothing here normalises:
//! an empty name stays empty and a negative bound stays negative.

use super::vocab::{IntWidth, Layout, Transport};

/// The file-level vocabulary the walk reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileAnnotations {
    /// Overrides the emitted namespace; empty derives it from the proto package.
    pub namespace: String,
    /// Overrides the ROS 2 package name.
    pub ros_package: String,
    /// Overrides the JVM package for the Wire target.
    pub jvm_package: String,
    /// A declared Cap'n Proto file ID, or 0 to derive one from the path.
    pub capnp_id: i64,
    /// The FlatBuffers file_identifier: exactly four bytes, or empty for none.
    pub identifier: String,
    /// The FlatBuffers file_extension.
    pub extension: String,
    /// Extra .fbs includes to emit verbatim.
    pub includes: Vec<String>,
}

/// The message-level vocabulary the walk reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageAnnotations {
    /// Packed or evolvable record shape.
    pub layout: Layout,
    /// A declared Cap'n Proto type ID, or 0 to derive one.
    pub capnp_id: i64,
    /// Overrides the emitted ROS type name.
    pub ros_name: String,
    /// Restricts the message to the named targets; empty means all.
    pub targets: Vec<String>,
    /// Excludes the message from every target; it still consumes its slots.
    pub skip: bool,
    /// Emits FlatBuffers fields in declaration order.
    pub original_order: bool,
    /// Marks the message as the .fbs root_type.
    pub fbs_root: bool,
}

/// The field-level vocabulary the walk reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldAnnotations {
    /// Pins the field to a target slot; zero means unpinned.
    pub ordinal: i32,
    /// Excludes the field; it still consumes its ordinal.
    pub skip: bool,
    /// Marks the FlatBuffers sort key.
    pub key: bool,
    /// Requests string sharing in the emitted buffer.
    pub shared: bool,
    /// Bounds a string or repeated field for ROS.
    pub max_len: i32,
    /// Fixes the length of a string or repeated field for ROS.
    pub fixed_len: i32,
    /// The default value literal for a ROS message field.
    pub ros_default: String,
    /// Places the field in a named Cap'n Proto group.
    pub capnp_group: String,
    /// Restricts the field to the named targets; empty means all.
    pub targets: Vec<String>,
}

/// The enum-level vocabulary the walk reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnumAnnotations {
    /// The declared integer width.
    pub underlying: IntWidth,
    /// Emits the enum as FlatBuffers bit_flags.
    pub bit_flags: bool,
    /// Excludes the enum from every target.
    pub skip: bool,
}

/// The enum-value vocabulary the walk reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnumValueAnnotations {
    /// Pins the value to a slot; zero means unpinned.
    pub ordinal: i32,
    /// Excludes the value, which still consumes its ordinal.
    pub skip: bool,
}

/// The oneof-level vocabulary the walk reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OneofAnnotations {
    /// Overrides the generated union type name; empty derives it.
    pub union_name: String,
    /// Excludes the union.
    pub skip: bool,
}

/// The service-level vocabulary the walk reads. `capnp_interface` and
/// `ros_service` are `Option`s because a declaration of false is not the same
/// as no declaration: both have a computed default that it overrides.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServiceAnnotations {
    /// A declared Cap'n Proto interface ID, or 0 to derive one.
    pub capnp_id: i64,
    /// Restricts the service to the named targets; empty means all.
    pub targets: Vec<String>,
    /// Excludes the service from every target.
    pub skip: bool,
    /// Forces an interface on or off; `None` computes it.
    pub capnp_interface: Option<bool>,
    /// Forces a .srv on or off; `None` computes it.
    pub ros_service: Option<bool>,
    /// The declared eRPC service id, or 0 for none.
    pub erpc_id: i32,
}

/// The method-level vocabulary the walk reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MethodAnnotations {
    /// Pins the Cap'n Proto method ordinal; zero means unpinned.
    pub ordinal: i32,
    /// Overrides the emitted ROS service or action name.
    pub ros_name: String,
    /// Restricts the method to the named targets; empty means all.
    pub targets: Vec<String>,
    /// Excludes the method, which still consumes its ordinal.
    pub skip: bool,
    /// How the messages of the method move.
    pub transport: Transport,
    /// Overrides the published topic name; empty derives it.
    pub topic: String,
}

/// A `google.api.resource` (AIP-123). `name_field` is left empty by the reader:
/// the field that carries IDENTIFIER is known only to the walk of the fields.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Resource {
    /// The resource type, such as "sensors.example.com/Sensor".
    pub type_: String,
    /// The name templates it may be addressed by.
    pub patterns: Vec<String>,
    /// The singular form.
    pub singular: String,
    /// The plural form.
    pub plural: String,
    /// The field that carries the resource name.
    pub name_field: String,
}

/// The spellings of the options of a plugin's vocabulary, for the hints of
/// diagnostics. An empty one falls back to a description of the effect.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vocabulary {
    /// The option that pins a field to a slot.
    pub field_ordinal: String,
    /// The option that fixes the length of a repeated field.
    pub field_fixed_len: String,
    /// The option that declares the integer width of an enum.
    pub enum_underlying: String,
    /// The option that excludes a method.
    pub method_skip: String,
    /// The option that overrides the ROS package of a file.
    pub file_ros_package: String,
}

/// Names the options of buffers.v1 for the hints of diagnostics.
pub fn spellings() -> Vocabulary {
    Vocabulary {
        field_ordinal: "(buffers.v1.field).ordinal".into(),
        field_fixed_len: "(buffers.v1.field).fixed_len".into(),
        enum_underlying: "(buffers.v1.enumeration).underlying".into(),
        method_skip: "(buffers.v1.method).skip".into(),
        file_ros_package: "(buffers.v1.file).ros_package".into(),
    }
}
