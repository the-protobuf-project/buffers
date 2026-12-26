//! Reading flag values as Go's flag library does.

use buffers_core::diag::go_quote;

/// Parses a boolean the way `strconv.ParseBool` does.
pub fn go_bool(text: &str) -> Result<bool, String> {
    match text {
        "1" | "t" | "T" | "TRUE" | "true" | "True" => Ok(true),
        "0" | "f" | "F" | "FALSE" | "false" | "False" => Ok(false),
        _ => Err(format!(
            "strconv.ParseBool: parsing {}: invalid syntax",
            go_quote(text)
        )),
    }
}

/// Splits each value of a string-slice flag as one CSV record, as pflag does:
/// commas separate, a double-quoted field may hold commas and `""` is a quote.
/// An empty value adds nothing. Repeating the flag adds to the list.
pub fn csv_values(values: &[String]) -> Vec<String> {
    values.iter().flat_map(|v| csv_record(v)).collect()
}

/// One CSV record. A stray quote is kept as text rather than reported.
fn csv_record(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    let (mut fields, mut field) = (Vec::new(), String::new());
    let (mut quoted, mut at_start) = (false, true);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' if quoted => quoted = false,
            '"' if at_start => quoted = true,
            ',' if !quoted => {
                fields.push(std::mem::take(&mut field));
                at_start = true;
                continue;
            }
            other => field.push(other),
        }
        at_start = false;
    }
    fields.push(field);
    fields
}
