//! The integer width an enum is projected onto, and what each width can hold.
//!
//! The variants live in [`crate::options::IntWidth`]; this adds the behaviour
//! that rejects a value that does not fit rather than letting a downstream
//! compiler truncate it.

use crate::options::IntWidth;

/// What an [`IntWidth`] knows about itself.
pub trait IntWidthExt {
    /// The width in bits; an unspecified width is proto's own 32.
    fn bits(self) -> u32;
    /// Whether the width carries a sign; an unspecified width does.
    fn signed(self) -> bool;
    /// The inclusive range of values the width can hold. An unsigned 64-bit
    /// width gives `i64::MAX` as its top, as no enum value can exceed it.
    fn range(self) -> (i64, i64);
    /// The number of the width: 0 for unspecified, 1 for int8 up to 8 for uint64.
    fn code(self) -> u8;
    /// The lower-case name: `unspecified`, `int8`, `uint8` and so on.
    fn name(self) -> &'static str;
}

impl IntWidthExt for IntWidth {
    fn bits(self) -> u32 {
        match self {
            IntWidth::Int8 | IntWidth::Uint8 => 8,
            IntWidth::Int16 | IntWidth::Uint16 => 16,
            IntWidth::Int32 | IntWidth::Uint32 => 32,
            IntWidth::Int64 | IntWidth::Uint64 => 64,
            IntWidth::Unspecified => 32,
        }
    }

    fn signed(self) -> bool {
        matches!(
            self,
            IntWidth::Int8
                | IntWidth::Int16
                | IntWidth::Int32
                | IntWidth::Int64
                | IntWidth::Unspecified
        )
    }

    fn range(self) -> (i64, i64) {
        let bits = self.bits();
        if self.signed() {
            // For 64 bits the shift wraps to i64::MIN and the subtraction back to i64::MAX, as in Go.
            let hi = (1i64 << (bits - 1)).wrapping_sub(1);
            return (-hi - 1, hi);
        }
        if bits == 64 {
            return (0, i64::MAX);
        }
        (0, (1i64 << bits) - 1)
    }

    fn code(self) -> u8 {
        match self {
            IntWidth::Unspecified => 0,
            IntWidth::Int8 => 1,
            IntWidth::Uint8 => 2,
            IntWidth::Int16 => 3,
            IntWidth::Uint16 => 4,
            IntWidth::Int32 => 5,
            IntWidth::Uint32 => 6,
            IntWidth::Int64 => 7,
            IntWidth::Uint64 => 8,
        }
    }

    fn name(self) -> &'static str {
        const NAMES: [&str; 9] = [
            "unspecified",
            "int8",
            "uint8",
            "int16",
            "uint16",
            "int32",
            "uint32",
            "int64",
            "uint64",
        ];
        NAMES[usize::from(self.code())]
    }
}
