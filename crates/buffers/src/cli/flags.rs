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
/// An empty value adds nothing. Repeating the flag adds to the list. A value that
/// is not a well-formed record fails as pflag reports it, naming `flag`.
pub fn csv_values(values: &[String], flag: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for v in values.iter().filter(|v| !v.is_empty()) {
        let fields = super::csv::record(v).map_err(|why| {
            format!(
                "invalid argument {} for \"{flag}\" flag: {why}",
                go_quote(v)
            )
        })?;
        out.extend(fields);
    }
    Ok(out)
}
