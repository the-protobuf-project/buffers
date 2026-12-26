//! The well-known type table: the `google.protobuf.*` messages every target has
//! an opinion about, and `NullValue`, the one that is an enum.

/// Identifies a `google.protobuf.*` type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WellKnown {
    /// Not a `google.protobuf` type of this table.
    #[default]
    None,
    /// `google.protobuf.Any`.
    Any,
    /// `google.protobuf.Timestamp`.
    Timestamp,
    /// `google.protobuf.Duration`.
    Duration,
    /// `google.protobuf.Struct`.
    Struct,
    /// `google.protobuf.Value`.
    Value,
    /// `google.protobuf.ListValue`.
    ListValue,
    /// `google.protobuf.NullValue`.
    NullValue,
    /// `google.protobuf.FieldMask`.
    FieldMask,
    /// `google.protobuf.Empty`.
    Empty,
    /// `google.protobuf.DoubleValue`.
    DoubleValue,
    /// `google.protobuf.FloatValue`.
    FloatValue,
    /// `google.protobuf.Int64Value`.
    Int64Value,
    /// `google.protobuf.UInt64Value`.
    Uint64Value,
    /// `google.protobuf.Int32Value`.
    Int32Value,
    /// `google.protobuf.UInt32Value`.
    Uint32Value,
    /// `google.protobuf.BoolValue`.
    BoolValue,
    /// `google.protobuf.StringValue`.
    StringValue,
    /// `google.protobuf.BytesValue`.
    BytesValue,
}

/// The scalar a wrapper type boxes. The graph maps each to its own kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrapped {
    /// A double.
    Double,
    /// A float.
    Float,
    /// An int64.
    Int64,
    /// A uint64.
    Uint64,
    /// An int32.
    Int32,
    /// A uint32.
    Uint32,
    /// A bool.
    Bool,
    /// A string.
    String,
    /// Bytes.
    Bytes,
}

/// The lookup: full proto names.
const TABLE: [(&str, WellKnown); 18] = [
    ("google.protobuf.Any", WellKnown::Any),
    ("google.protobuf.Timestamp", WellKnown::Timestamp),
    ("google.protobuf.Duration", WellKnown::Duration),
    ("google.protobuf.Struct", WellKnown::Struct),
    ("google.protobuf.Value", WellKnown::Value),
    ("google.protobuf.ListValue", WellKnown::ListValue),
    ("google.protobuf.NullValue", WellKnown::NullValue),
    ("google.protobuf.FieldMask", WellKnown::FieldMask),
    ("google.protobuf.Empty", WellKnown::Empty),
    ("google.protobuf.DoubleValue", WellKnown::DoubleValue),
    ("google.protobuf.FloatValue", WellKnown::FloatValue),
    ("google.protobuf.Int64Value", WellKnown::Int64Value),
    ("google.protobuf.UInt64Value", WellKnown::Uint64Value),
    ("google.protobuf.Int32Value", WellKnown::Int32Value),
    ("google.protobuf.UInt32Value", WellKnown::Uint32Value),
    ("google.protobuf.BoolValue", WellKnown::BoolValue),
    ("google.protobuf.StringValue", WellKnown::StringValue),
    ("google.protobuf.BytesValue", WellKnown::BytesValue),
];

/// Returns the [`WellKnown`] of a full proto name, or [`WellKnown::None`].
pub fn classify(full_name: &str) -> WellKnown {
    TABLE
        .iter()
        .find(|(n, _)| *n == full_name)
        .map_or(WellKnown::None, |(_, w)| *w)
}

impl WellKnown {
    /// Returns the scalar a wrapper type boxes, or nothing for other types.
    pub fn wrapper(self) -> Option<Wrapped> {
        Some(match self {
            Self::DoubleValue => Wrapped::Double,
            Self::FloatValue => Wrapped::Float,
            Self::Int64Value => Wrapped::Int64,
            Self::Uint64Value => Wrapped::Uint64,
            Self::Int32Value => Wrapped::Int32,
            Self::Uint32Value => Wrapped::Uint32,
            Self::BoolValue => Wrapped::Bool,
            Self::StringValue => Wrapped::String,
            Self::BytesValue => Wrapped::Bytes,
            _ => return Option::None,
        })
    }

    /// Reports whether the type is a point in time or a span of it.
    pub fn temporal(self) -> bool {
        matches!(self, Self::Timestamp | Self::Duration)
    }

    /// Returns the full proto name, or "none" for [`WellKnown::None`].
    pub fn name(self) -> &'static str {
        TABLE
            .iter()
            .find(|(_, w)| *w == self)
            .map_or("none", |(n, _)| n)
    }
}

/// Reports whether an enum field is `google.protobuf.NullValue`: `is_enum` is
/// whether the field's kind is enum, `enum_name` its enum's full name.
pub fn is_null_value(is_enum: bool, enum_name: &str) -> bool {
    is_enum && enum_name == "google.protobuf.NullValue"
}
