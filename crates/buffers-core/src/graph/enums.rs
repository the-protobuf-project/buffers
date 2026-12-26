//! Enums and their values.

use crate::ledger::OrdinalSource;
use crate::options::IntWidth;

/// One proto enum.
#[derive(Clone, Debug)]
pub struct Enum {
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
    /// The integer width a target that needs one should use.
    pub underlying: IntWidth,
    /// Renders the enum as a FlatBuffers bitmask.
    pub bit_flags: bool,
    /// Excludes the enum from every target.
    pub skip: bool,
    /// The values, in declaration order.
    pub values: Vec<EnumValue>,
}

/// One enumerant.
#[derive(Clone, Debug)]
pub struct EnumValue {
    /// The full proto name.
    pub node: String,
    /// The name as proto spells it.
    pub name: String,
    /// The proto value, which may be sparse.
    pub number: i32,
    /// The 0-based contiguous position Cap'n Proto requires.
    pub ordinal: i32,
    /// Where the ordinal came from.
    pub ordinal_source: OrdinalSource,
    /// The leading comment, as prose.
    pub doc: String,
    /// Excludes the value; it still consumes its ordinal.
    pub skip: bool,
}
