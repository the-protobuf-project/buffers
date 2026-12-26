//! A reader of encoded messages, for the one place that reads descriptors.

/// One field of an encoded message: its number and, for a length-delimited
/// one, its payload.
pub(super) type Raw<'a> = (u32, Option<&'a [u8]>);

/// The error for bytes that are not a descriptor.
pub(super) fn bad() -> String {
    "the request holds a descriptor that does not decode".to_string()
}

/// Reads a varint, and the bytes after it.
fn varint(b: &[u8]) -> Option<(u64, &[u8])> {
    let mut v = 0u64;
    for (i, &byte) in b.iter().enumerate().take(10) {
        v |= u64::from(byte & 0x7f) << (7 * i);
        if byte & 0x80 == 0 {
            return Some((v, &b[i + 1..]));
        }
    }
    None
}

/// The fields of an encoded message.
pub(super) fn fields(mut b: &[u8]) -> Result<Vec<Raw<'_>>, String> {
    let mut out = Vec::new();
    while !b.is_empty() {
        let (tag, rest) = varint(b).ok_or_else(bad)?;
        let number = u32::try_from(tag >> 3).map_err(|_| bad())?;
        b = match tag & 7 {
            0 => varint(rest).ok_or_else(bad)?.1,
            1 => rest.get(8..).ok_or_else(bad)?,
            5 => rest.get(4..).ok_or_else(bad)?,
            2 => {
                let (len, rest) = varint(rest).ok_or_else(bad)?;
                let len = usize::try_from(len).map_err(|_| bad())?;
                out.push((number, Some(rest.get(..len).ok_or_else(bad)?)));
                rest.get(len..).ok_or_else(bad)?
            }
            _ => return Err(bad()),
        };
    }
    Ok(out)
}

/// The payloads of the length-delimited fields with the number.
pub(super) fn payloads<'a>(fs: &'a [Raw<'a>], number: u32) -> impl Iterator<Item = &'a [u8]> {
    fs.iter()
        .filter(move |(n, _)| *n == number)
        .filter_map(|(_, p)| *p)
}

/// The text of the first field with the number.
pub(super) fn text(fs: &[Raw<'_>], number: u32) -> String {
    payloads(fs, number)
        .next()
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .unwrap_or_default()
}
