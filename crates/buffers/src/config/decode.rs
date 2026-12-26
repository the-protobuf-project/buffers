//! Turns the bytes of a config file into text the way the YAML reader does.

/// Decodes a file: UTF-16 when it starts with a byte-order mark for it, UTF-8
/// otherwise. The error is the reader's sentence, without the `parse PATH: ` part.
pub(crate) fn text(data: Vec<u8>) -> Result<String, String> {
    match data.as_slice() {
        [0xff, 0xfe, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => utf16(rest, u16::from_be_bytes),
        _ => String::from_utf8(data).map_err(|e| utf8_reason(&e)),
    }
}

/// Decodes UTF-16 units that follow the byte-order mark.
fn utf16(rest: &[u8], unit: fn([u8; 2]) -> u16) -> Result<String, String> {
    if !rest.len().is_multiple_of(2) {
        return Err("yaml: incomplete UTF-16 character".to_string());
    }
    let (pairs, _) = rest.as_chunks::<2>();
    let units = pairs.iter().map(|c| unit(*c));
    char::decode_utf16(units)
        .collect::<Result<String, _>>()
        .map_err(|_| "yaml: invalid UTF-16 surrogate pair".to_string())
}

/// Names the first bad byte as the YAML reader does.
fn utf8_reason(e: &std::string::FromUtf8Error) -> String {
    let at = e.utf8_error().valid_up_to();
    let what = match (e.utf8_error().error_len(), e.as_bytes().get(at)) {
        (None, _) => "incomplete UTF-8 octet sequence",
        (Some(_), Some(b)) if (0x80..0xc2).contains(b) || *b >= 0xf5 => {
            "invalid leading UTF-8 octet"
        }
        _ => "invalid trailing UTF-8 octet",
    };
    format!("yaml: {what}")
}
