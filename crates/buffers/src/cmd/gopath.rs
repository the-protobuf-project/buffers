//! Go's `path/filepath` joining, for the paths the commands print.

/// Joins elements with `/` and cleans the result as `filepath.Join` does:
/// empty elements are dropped, `.` and `..` are folded and no trailing slash
/// remains. Nothing at all gives the empty string.
pub fn join(base: &str, rel: &str) -> String {
    let parts: Vec<&str> = [base, rel].into_iter().filter(|p| !p.is_empty()).collect();
    if parts.is_empty() {
        return String::new();
    }
    clean(&parts.join("/"))
}

/// Cleans a path lexically, as `filepath.Clean` does.
pub fn clean(path: &str) -> String {
    let rooted = path.starts_with('/');
    let mut out: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => match out.last() {
                Some(&last) if last != ".." => {
                    out.pop();
                }
                _ if rooted => {}
                _ => out.push(".."),
            },
            other => out.push(other),
        }
    }
    let body = out.join("/");
    match (rooted, body.is_empty()) {
        (true, _) => format!("/{body}"),
        (false, true) => ".".to_string(),
        (false, false) => body,
    }
}

/// The directory part of a path, as `filepath.Dir` gives it.
pub fn dir(path: &str) -> String {
    match path.rfind('/') {
        Some(i) => clean(&path[..=i]),
        None => ".".to_string(),
    }
}
