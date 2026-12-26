//! Finding option bytes in an IR node and decoding them.

use kiln_abi::irv1::Opt;
use kiln_abi::prost::Message;
use std::fmt;

/// An option value that does not decode. The text is the one the Go tool gives
/// for the same bytes, which it meets while reading the request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptionError(&'static str);

impl OptionError {
    /// The text of protobuf-go for bytes that are not the wire format.
    pub(crate) const WIRE: OptionError =
        OptionError("proto: cannot parse invalid wire-format data");
    /// The text of protobuf-go for a string that is not UTF-8.
    pub(crate) const UTF8: OptionError = OptionError("string field contains invalid UTF-8");
}

impl fmt::Display for OptionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for OptionError {}

/// Returns the bytes of the option with the given extension number, or `None`
/// when there is none. When it is listed more than once the values are joined,
/// which protobuf reads as one message with the later fields on top.
pub fn option_bytes(opts: &[Opt], number: i32) -> Option<Vec<u8>> {
    let mut found: Option<Vec<u8>> = None;
    for o in opts.iter().filter(|o| o.number == number) {
        found
            .get_or_insert_with(Vec::new)
            .extend_from_slice(&o.value);
    }
    found
}

/// Decodes the bytes of an option message. Bytes that are not the wire format
/// give [`OptionError`] with the text of the Go tool.
pub fn decode<M: Message + Default>(bytes: &[u8]) -> Result<M, OptionError> {
    M::decode(bytes).map_err(|e| {
        if e.to_string().contains("invalid string value") {
            OptionError::UTF8
        } else {
            OptionError::WIRE
        }
    })
}

/// Reads the varints of bytes, as a repeated enum is written, packed or not.
pub(crate) fn varints(mut bytes: &[u8]) -> Result<Vec<u64>, OptionError> {
    let mut out = Vec::new();
    while !bytes.is_empty() {
        let mut v = 0u64;
        let mut n = 0;
        loop {
            let b = *bytes.get(n).ok_or(OptionError::WIRE)?;
            if n == 9 && b > 1 {
                return Err(OptionError::WIRE);
            }
            v |= u64::from(b & 0x7f) << (7 * n);
            n += 1;
            if b & 0x80 == 0 {
                break;
            }
        }
        out.push(v);
        bytes = &bytes[n..];
    }
    Ok(out)
}
