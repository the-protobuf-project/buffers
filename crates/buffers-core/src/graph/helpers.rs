//! The reads of the walk that no annotation reader does: `java_package`,
//! `go_package`, `google.api.field_info` and the leading-comment text.

use crate::options::{OptionError, decode};
use kiln_abi::irv1::Opt;
use kiln_abi::prost;

/// The extension number of `google.api.field_info`, a field option.
const FIELD_INFO: i32 = 291_403_980;
/// The number of `java_package` in `FileOptions`.
const JAVA_PACKAGE: i32 = 1;
/// The number of `go_package` in `FileOptions`.
const GO_PACKAGE: i32 = 11;

/// The fields of `google.api.FieldInfo` that are read.
#[derive(Clone, PartialEq, prost::Message)]
#[prost(prost_path = "::kiln_abi::prost")]
struct FieldInfo {
    #[prost(int32, tag = "1")]
    format: i32,
}

/// The text of the last option with the number: protobuf keeps the last of a
/// singular value that is written twice.
fn string_option(opts: &[Opt], number: i32) -> String {
    opts.iter()
        .rev()
        .find(|o| o.number == number)
        .map(|o| String::from_utf8_lossy(&o.value).into_owned())
        .unwrap_or_default()
}

/// The file's `java_package`, the default of the Wire JVM package.
pub fn java_package(opts: &[Opt]) -> String {
    string_option(opts, JAVA_PACKAGE)
}

/// Splits the file's `go_package` into an import path and a package name.
///
/// The option has two spellings, `path/to/pkg` and `path/to/pkg;alias`; the
/// alias, when there is one, is the package name rather than the last path
/// segment. Both are empty when the file declares none.
pub fn go_package(opts: &[Opt]) -> (String, String) {
    let raw = string_option(opts, GO_PACKAGE);
    if raw.is_empty() {
        return (String::new(), String::new());
    }
    if let Some((path, alias)) = raw.split_once(';') {
        return (path.to_string(), alias.to_string());
    }
    match raw.rfind('/') {
        Some(i) => (raw.clone(), raw[i + 1..].to_string()),
        None => (raw.clone(), raw),
    }
}

/// The name of a `google.api.FieldInfo.Format`: `UUID4`, `IPV4`, `IPV6` or
/// `IPV4_OR_IPV6`; the number for a value it does not know.
fn format_name(n: i32) -> String {
    match n {
        1 => "UUID4".to_string(),
        2 => "IPV4".to_string(),
        3 => "IPV6".to_string(),
        4 => "IPV4_OR_IPV6".to_string(),
        n => n.to_string(),
    }
}

/// Reads `google.api.field_info`'s format, such as `UUID4`; empty when the
/// field has none or says `FORMAT_UNSPECIFIED`.
pub fn format_of(opts: &[Opt]) -> Result<String, OptionError> {
    let mut joined: Option<Vec<u8>> = None;
    for o in opts.iter().filter(|o| o.number == FIELD_INFO) {
        joined
            .get_or_insert_with(Vec::new)
            .extend_from_slice(&o.value);
    }
    let Some(bytes) = joined else {
        return Ok(String::new());
    };
    let info: FieldInfo = decode(&bytes)?;
    Ok(if info.format == 0 {
        String::new()
    } else {
        format_name(info.format)
    })
}

/// Renders a leading comment as plain prose: the `//` markers and the single
/// space after them are stripped, every line is trimmed, and the line structure
/// is kept. Trailing blank lines carry no meaning and are dropped.
pub fn doc_of(comment: &str) -> String {
    if comment.is_empty() {
        return String::new();
    }
    let mut lines: Vec<&str> = comment
        .trim_end_matches('\n')
        .split('\n')
        .map(|line| {
            let line = line.trim_matches(char::is_whitespace);
            let line = line.strip_prefix("//").unwrap_or(line);
            line.strip_prefix(' ').unwrap_or(line)
        })
        .collect();
    while lines
        .last()
        .is_some_and(|l| l.trim_matches(char::is_whitespace).is_empty())
    {
        lines.pop();
    }
    lines.join("\n")
}
