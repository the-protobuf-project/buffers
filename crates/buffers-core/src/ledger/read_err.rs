//! Go-shaped error texts for the lock reader.
//!
//! yaml.v3 reports a decoding problem as `yaml: unmarshal errors:` with one
//! `  line N: ...` per problem; this module rebuilds those sentences by hand.

/// The Go type that owns a set of keys, found from the keys serde offered.
pub fn go_type_of(expected: &[String]) -> &'static str {
    let has = |k: &str| expected.iter().any(|e| e == k);
    if has("version") {
        "buffers.Lock"
    } else if has("message") {
        "buffers.MessageSlots"
    } else if has("enum") {
        "buffers.EnumSlots"
    } else if has("service") {
        "buffers.ServiceSlots"
    } else if has("number") {
        "buffers.SlotEntry"
    } else {
        "buffers.MethodEntry"
    }
}

/// `yaml: unmarshal errors:\n  line N: field X not found in type T`.
pub fn unknown_field(line: usize, field: &str, go_type: &str) -> String {
    format!("yaml: unmarshal errors:\n  line {line}: field {field} not found in type {go_type}")
}

/// `yaml: unmarshal errors:\n  line N: MSG`, the shape yaml.v3 gives a type problem.
pub fn type_error(line: usize, msg: &str) -> String {
    format!("yaml: unmarshal errors:\n  line {line}: {msg}")
}

/// The part of a reader message that starts at `cannot unmarshal`, up to the
/// reader's own position suffix.
pub fn cannot_unmarshal(text: &str) -> Option<&str> {
    let from = text.find("cannot unmarshal ")?;
    let rest = &text[from..];
    Some(rest.rsplit_once(" at line ").map_or(rest, |(head, _)| head))
}

/// The key a duplicate-key message names.
pub fn duplicate_key(text: &str) -> Option<&str> {
    let rest = text.split("duplicate mapping key: ").nth(1)?;
    rest.split(", set ").next()
}

/// The line of the first definition of `key` before `line`, found in the source
/// at the column of the repeat: the nearest earlier line that starts with
/// `key:` there (unquoted, or in either kind of quotes).
pub fn first_definition(data: &[u8], key: &str, line: usize, column: usize) -> Option<usize> {
    let text = String::from_utf8_lossy(data);
    let text = text.trim_start_matches('\u{feff}');
    let col = column.saturating_sub(1);
    let starts = [
        format!("{key}:"),
        format!("\"{key}\":"),
        format!("'{key}':"),
    ];
    let found = text
        .lines()
        .enumerate()
        .take(line.saturating_sub(1))
        .filter(|(_, l)| {
            let at: String = l.chars().skip(col).collect();
            starts.iter().any(|s| at.starts_with(s.as_str()))
        });
    found.last().map(|(i, _)| i + 1)
}
