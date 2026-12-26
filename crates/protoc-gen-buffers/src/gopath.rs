//! The parts of Go's `path` package and of protobuf-go's name sanitising that
//! the Go import path rules use, so that the same paths give the same names.

/// Go's `path.Clean`: the shortest path that names the same place.
fn clean(p: &str) -> String {
    if p.is_empty() {
        return ".".into();
    }
    let rooted = p.starts_with('/');
    let mut out: Vec<&str> = Vec::new();
    for seg in p.split('/') {
        match seg {
            "" | "." => {}
            ".." => match out.last() {
                Some(&last) if last != ".." => {
                    out.pop();
                }
                _ if !rooted => out.push(".."),
                _ => {}
            },
            s => out.push(s),
        }
    }
    let body = out.join("/");
    match (rooted, body.is_empty()) {
        (true, true) => "/".into(),
        (true, false) => format!("/{body}"),
        (false, true) => ".".into(),
        (false, false) => body,
    }
}

/// Go's `path.Dir`: everything before the last element, cleaned.
pub(crate) fn dir(p: &str) -> String {
    let end = p.rfind('/').map_or(0, |i| i + 1);
    clean(&p[..end])
}

/// Go's `path.Base`: the last element, after trailing slashes are cut.
pub(crate) fn base(p: &str) -> String {
    if p.is_empty() {
        return ".".into();
    }
    let t = p.trim_end_matches('/');
    let t = t.rfind('/').map_or(t, |i| &t[i + 1..]);
    if t.is_empty() { "/".into() } else { t.into() }
}

/// The keywords of Go, which cannot be package names.
const KEYWORDS: [&str; 25] = [
    "break",
    "default",
    "func",
    "interface",
    "select",
    "case",
    "defer",
    "go",
    "map",
    "struct",
    "chan",
    "else",
    "goto",
    "package",
    "switch",
    "const",
    "fallthrough",
    "if",
    "range",
    "type",
    "continue",
    "for",
    "import",
    "return",
    "var",
];

/// protobuf-go's `strs.GoSanitized`: every character that is no letter and no
/// digit becomes "_", and a name that starts with no letter or is a keyword gets
/// a "_" in front.
pub(crate) fn go_sanitized(s: &str) -> String {
    let s: String = s
        .chars()
        .map(|c| {
            if c.is_alphabetic() || c.is_numeric() {
                c
            } else {
                '_'
            }
        })
        .collect();
    let starts_with_letter = s.chars().next().is_some_and(char::is_alphabetic);
    if KEYWORDS.contains(&s.as_str()) || !starts_with_letter {
        format!("_{s}")
    } else {
        s
    }
}
