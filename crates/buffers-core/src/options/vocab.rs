//! The neutral enums of the annotation model, one for each concept a
//! vocabulary can express, and the conversions from the buffers.v1 enums.

use crate::pb;
use std::fmt;

/// Whether a record is evolvable or packed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Layout {
    /// The build has not decided yet.
    #[default]
    Unspecified,
    /// The evolvable, vtable-backed record.
    Table,
    /// The packed, fixed-size record.
    Struct,
}

impl fmt::Display for Layout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Layout::Table => "table",
            Layout::Struct => "struct",
            Layout::Unspecified => "unspecified",
        })
    }
}

/// One `google.api.field_behavior` value (AIP-203).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Behavior {
    /// The field declared none.
    #[default]
    Unspecified,
    /// The caller may omit the field.
    Optional,
    /// The caller must supply the field.
    Required,
    /// The server sets the field and the client may not.
    OutputOnly,
    /// The client sets the field and the server never returns it.
    InputOnly,
    /// The field is settable at creation and not after.
    Immutable,
    /// The order of the repeated field carries no meaning.
    UnorderedList,
    /// The default of the field is not the zero value.
    NonEmptyDefault,
    /// The field carries the name of a resource (AIP-122).
    Identifier,
}

impl fmt::Display for Behavior {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Behavior::Optional => "OPTIONAL",
            Behavior::Required => "REQUIRED",
            Behavior::OutputOnly => "OUTPUT_ONLY",
            Behavior::InputOnly => "INPUT_ONLY",
            Behavior::Immutable => "IMMUTABLE",
            Behavior::UnorderedList => "UNORDERED_LIST",
            Behavior::NonEmptyDefault => "NON_EMPTY_DEFAULT",
            Behavior::Identifier => "IDENTIFIER",
            Behavior::Unspecified => "BEHAVIOR_UNSPECIFIED",
        })
    }
}

impl Behavior {
    /// Converts a number of `google.api.FieldBehavior`. A number that is not
    /// one of the eight values, `FIELD_BEHAVIOR_UNSPECIFIED` included, gives
    /// `None`, and the caller leaves it out.
    pub fn from_api(n: i32) -> Option<Behavior> {
        Some(match n {
            1 => Behavior::Optional,
            2 => Behavior::Required,
            3 => Behavior::OutputOnly,
            4 => Behavior::InputOnly,
            5 => Behavior::Immutable,
            6 => Behavior::UnorderedList,
            7 => Behavior::NonEmptyDefault,
            8 => Behavior::Identifier,
            _ => return None,
        })
    }
}

/// How the messages of a method move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Transport {
    /// The build classifies from the shape of the method.
    #[default]
    Unspecified,
    /// A request and response pair.
    Call,
    /// A one-way publication.
    Topic,
    /// A goal, feedback and result triple.
    Action,
}

impl fmt::Display for Transport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Transport::Call => "call",
            Transport::Topic => "topic",
            Transport::Action => "action",
            Transport::Unspecified => "unspecified",
        })
    }
}

/// The integer width a target projects an enum onto.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IntWidth {
    /// The default, which is the signed int32 of proto.
    #[default]
    Unspecified,
    /// A signed byte.
    Int8,
    /// An unsigned byte.
    Uint8,
    /// A signed 16-bit integer.
    Int16,
    /// An unsigned 16-bit integer.
    Uint16,
    /// A signed 32-bit integer.
    Int32,
    /// An unsigned 32-bit integer.
    Uint32,
    /// A signed 64-bit integer.
    Int64,
    /// An unsigned 64-bit integer.
    Uint64,
}

/// Converts a buffers.v1 layout; a number it does not know is unspecified.
pub(crate) fn layout_of(n: i32) -> Layout {
    match pb::Layout::try_from(n) {
        Ok(pb::Layout::Table) => Layout::Table,
        Ok(pb::Layout::Struct) => Layout::Struct,
        _ => Layout::Unspecified,
    }
}

/// Converts a buffers.v1 integer width; a number it does not know is unspecified.
pub(crate) fn width_of(n: i32) -> IntWidth {
    match pb::IntWidth::try_from(n) {
        Ok(pb::IntWidth::Int8) => IntWidth::Int8,
        Ok(pb::IntWidth::Uint8) => IntWidth::Uint8,
        Ok(pb::IntWidth::Int16) => IntWidth::Int16,
        Ok(pb::IntWidth::Uint16) => IntWidth::Uint16,
        Ok(pb::IntWidth::Int32) => IntWidth::Int32,
        Ok(pb::IntWidth::Uint32) => IntWidth::Uint32,
        Ok(pb::IntWidth::Int64) => IntWidth::Int64,
        Ok(pb::IntWidth::Uint64) => IntWidth::Uint64,
        _ => IntWidth::Unspecified,
    }
}

/// Converts a buffers.v1 transport; a number it does not know is unspecified.
pub(crate) fn transport_of(n: i32) -> Transport {
    match pb::Transport::try_from(n) {
        Ok(pb::Transport::Call) => Transport::Call,
        Ok(pb::Transport::Topic) => Transport::Topic,
        Ok(pb::Transport::Action) => Transport::Action,
        _ => Transport::Unspecified,
    }
}
