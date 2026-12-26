//! Go's `path` rules, once, for every crate that must word a path as Go does.
//!
//! The four copies this replaces agreed on every input, so there is one
//! behaviour: lexical cleaning, joining and the directory part.

/// Go's `path.Clean`: the shortest path that names the same place.
///
/// An empty path is `.`; `..` above a rooted path is dropped and above a
/// relative one kept.
pub fn clean(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    let rooted = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => match parts.last() {
                Some(&last) if last != ".." => {
                    parts.pop();
                }
                _ if rooted => {}
                _ => parts.push(".."),
            },
            other => parts.push(other),
        }
    }
    let body = parts.join("/");
    match (rooted, body.is_empty()) {
        (true, _) => format!("/{body}"),
        (false, true) => ".".to_string(),
        (false, false) => body,
    }
}

/// Go's `path.Join`: empty elements are dropped, the rest joined with `/` and
/// cleaned. Nothing left gives the empty string, not `.`.
pub fn join(elems: &[&str]) -> String {
    let kept: Vec<&str> = elems.iter().copied().filter(|e| !e.is_empty()).collect();
    if kept.is_empty() {
        String::new()
    } else {
        clean(&kept.join("/"))
    }
}

/// Go's `path.Dir`: everything up to the last slash, cleaned; `.` when there
/// is no slash.
pub fn dir(path: &str) -> String {
    let end = path.rfind('/').map_or(0, |i| i + 1);
    clean(&path[..end])
}
