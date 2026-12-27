//! The record types of the graph: a message, its fields and its oneofs.

use super::{Kind, allows};
use crate::ledger::{OrdinalSource, ReservedRange, Slot};
use crate::options::{Behavior, Layout, Resource};
use crate::wellknown::WellKnown;

/// One proto message.
#[derive(Clone, Debug)]
pub struct Message {
    /// The full proto name.
    pub node: String,
    /// The name without its scope.
    pub name: String,
    /// The proto package declaring it.
    pub package: String,
    /// The path of the file declaring it.
    pub file: String,
    /// The leading comment, as prose.
    pub doc: String,
    /// Resolved: never unspecified after a successful build.
    pub layout: Layout,
    /// The Cap'n Proto type id, declared or derived.
    pub capnp_id: u64,
    /// The ROS type name: the name unless overridden.
    pub ros_name: String,
    /// Restricts the message to the named targets; empty means all.
    pub targets: Vec<String>,
    /// Excludes the message from every target; it is still indexed.
    pub skip: bool,
    /// Emits FlatBuffers' original_order.
    pub original_order: bool,
    /// Marks the message as the root_type of its file.
    pub fbs_root: bool,
    /// The fields in ordinal order, which is ascending field number. The arms
    /// of a oneof are here too, once each.
    pub fields: Vec<Field>,
    /// The declared oneofs, without the synthetic ones of proto3 `optional`.
    pub oneofs: Vec<Oneof>,
    /// The ordinals held by a removed and reserved field.
    pub reserved: Vec<Slot>,
    /// The nested messages by full name, map entries among them, in the order
    /// the descriptor lists them.
    pub nested: Vec<String>,
    /// The nested enums by full name.
    pub enums: Vec<String>,
    /// Whether this is the synthetic message of a map field.
    pub is_map_entry: bool,
    /// The AIP-123 resource the message declares.
    pub resource: Option<Resource>,
    /// The well-known type this is, if any.
    pub well_known: WellKnown,
    /// The `reserved N to M;` spans, inclusive.
    pub(crate) reserved_ranges: Vec<ReservedRange>,
}

impl Message {
    /// The field with the given proto name.
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name == name)
    }

    /// The fields that survive to output: not skipped, and for the given
    /// target. An empty target filters on skip alone.
    pub fn live(&self, target: &str) -> Vec<&Field> {
        let keep = |f: &&Field| !f.skip && allows(&f.targets, target);
        self.fields.iter().filter(keep).collect()
    }
}

/// One field of a message, or the key or value of a map entry.
#[derive(Clone, Debug)]
pub struct Field {
    /// The full proto name; empty for the key and value of a map field.
    pub node: String,
    /// The proto name.
    pub name: String,
    /// The proto field number.
    pub number: i32,
    /// The target slot: contiguous and stable across builds.
    pub ordinal: i32,
    /// Where the ordinal came from.
    pub ordinal_source: OrdinalSource,
    /// The leading comment, as prose.
    pub doc: String,
    /// The proto type.
    pub kind: Kind,
    /// The full name of the message when the kind is a message.
    pub message: String,
    /// The full name of the enum when the kind is an enum.
    pub enum_name: String,
    /// The well-known type of a message field.
    pub well_known: WellKnown,
    /// Whether the field is a proto2 group, which is a message with a wire format of its own.
    pub group: bool,
    /// Whether the field is a list.
    pub repeated: bool,
    /// Explicit presence: the `optional` keyword.
    pub optional: bool,
    /// The key of a map field's entry.
    pub map_key: Option<Box<Field>>,
    /// The value of a map field's entry.
    pub map_value: Option<Box<Field>>,
    /// The full name of the oneof the field is an arm of.
    pub oneof: Option<String>,
    /// The `google.api.field_behavior` values.
    pub behavior: Vec<Behavior>,
    /// The type named by `google.api.resource_reference`.
    pub ref_type: String,
    /// Whether `ref_type` was declared as a child type.
    pub ref_child: bool,
    /// The `google.api.field_info` format, such as `UUID4`.
    pub format: String,
    /// Excludes the field; it still consumes its ordinal.
    pub skip: bool,
    /// Marks the FlatBuffers key field.
    pub key: bool,
    /// Emits FlatBuffers' shared on a string.
    pub shared: bool,
    /// Bounds a string or repeated field for ROS.
    pub max_len: u32,
    /// Makes a repeated field a fixed-size array.
    pub fixed_len: u32,
    /// A literal default for the ROS field.
    pub ros_default: String,
    /// The Cap'n Proto group the field is folded into.
    pub capnp_group: String,
    /// Restricts the field to the named targets; empty means all.
    pub targets: Vec<String>,
}

impl Field {
    /// A field of the given name and kind, with every other member empty.
    pub fn new(node: &str, name: &str, number: i32, kind: Kind) -> Field {
        Field {
            node: node.to_string(),
            name: name.to_string(),
            number,
            ordinal: 0,
            ordinal_source: OrdinalSource::Derived,
            doc: String::new(),
            kind,
            message: String::new(),
            enum_name: String::new(),
            well_known: WellKnown::None,
            group: false,
            repeated: false,
            optional: false,
            map_key: None,
            map_value: None,
            oneof: None,
            behavior: Vec::new(),
            ref_type: String::new(),
            ref_child: false,
            format: String::new(),
            skip: false,
            key: false,
            shared: false,
            max_len: 0,
            fixed_len: 0,
            ros_default: String::new(),
            capnp_group: String::new(),
            targets: Vec::new(),
        }
    }

    /// Whether the field carries the AIP-203 behavior.
    pub fn has(&self, b: Behavior) -> bool {
        self.behavior.contains(&b)
    }

    /// Whether AIP-203 marks the field REQUIRED.
    pub fn required(&self) -> bool {
        self.has(Behavior::Required)
    }
}

/// A proto oneof, which every target with a union renders as one.
#[derive(Clone, Debug)]
pub struct Oneof {
    /// The full proto name.
    pub node: String,
    /// The name as proto spells it.
    pub name: String,
    /// The leading comment, as prose.
    pub doc: String,
    /// The full name of the message declaring it.
    pub parent: String,
    /// The FlatBuffers union type name.
    pub union_name: String,
    /// Excludes the oneof and every arm in it.
    pub skip: bool,
    /// The full names of the arm fields, in ordinal order.
    pub fields: Vec<String>,
}
