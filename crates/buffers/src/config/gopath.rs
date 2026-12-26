//! Go's `path/filepath` and `strconv` behaviour that the config text depends on.

use std::path::Path;

/// Go's `filepath.Clean` on a slash-separated path.
pub(crate) fn clean(path: &str) -> String {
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

/// Go's `filepath.Join`: empty elements are dropped, the rest joined and cleaned.
pub(crate) fn join(elems: &[&str]) -> String {
    let kept: Vec<&str> = elems.iter().copied().filter(|e| !e.is_empty()).collect();
    if kept.is_empty() {
        String::new()
    } else {
        clean(&kept.join("/"))
    }
}

/// Go's `filepath.Dir`: everything but the last element, `.` when there is none.
pub(crate) fn dir(path: &Path) -> String {
    let text = path.to_string_lossy();
    let cut = text.rfind('/').map_or(0, |i| i + 1);
    let head = &text[..cut];
    clean(head)
}
