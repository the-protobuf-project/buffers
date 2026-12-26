//! Go's `path` and `filepath` rules for the few places the Go code leans on
//! them: cleaning, joining, splitting, extensions, relative paths and the walk.

use crate::error::{io_text, path_err};
use std::fs;

/// Cleans a path lexically, as `path.Clean` does.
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
            p => parts.push(p),
        }
    }
    let body = parts.join("/");
    match (rooted, body.is_empty()) {
        (true, _) => format!("/{body}"),
        (false, true) => ".".to_string(),
        (false, false) => body,
    }
}

/// Joins two path elements and cleans the result, as `path.Join` does.
pub(crate) fn join(a: &str, b: &str) -> String {
    match (a.is_empty(), b.is_empty()) {
        (true, true) => String::new(),
        (true, false) => clean(b),
        (false, true) => clean(a),
        (false, false) => clean(&format!("{a}/{b}")),
    }
}

/// Splits a path after its last slash into directory (with the slash) and file.
pub(crate) fn split(path: &str) -> (&str, &str) {
    match path.rfind('/') {
        Some(i) => (&path[..=i], &path[i + 1..]),
        None => ("", path),
    }
}

/// Returns all but the last element, cleaned, as `path.Dir` does.
pub(crate) fn dir(path: &str) -> String {
    clean(split(path).0)
}

/// Returns the file name extension including the dot, as `filepath.Ext` does.
pub(crate) fn ext(path: &str) -> &str {
    for (i, b) in path.bytes().enumerate().rev() {
        if b == b'/' {
            break;
        }
        if b == b'.' {
            return &path[i..];
        }
    }
    ""
}

/// Makes a path absolute against the working directory, as `filepath.Abs` does.
pub(crate) fn abs(path: &str) -> Result<String, String> {
    if path.starts_with('/') {
        return Ok(clean(path));
    }
    let cwd = std::env::current_dir().map_err(|e| format!("getwd: {}", io_text(&e)))?;
    Ok(join(&cwd.to_string_lossy(), path))
}

/// Returns the path of `target` relative to `base`, for a target below it.
pub(crate) fn rel(base: &str, target: &str) -> Option<String> {
    let (base, target) = (clean(base), clean(target));
    if base == target {
        return Some(".".to_string());
    }
    if base == "." {
        return Some(target);
    }
    let prefix = if base == "/" {
        base
    } else {
        format!("{base}/")
    };
    target.strip_prefix(&prefix).map(str::to_string)
}

/// One entry of a walk: its path and whether it is a directory.
pub(crate) struct Entry {
    /// The path, `root` as given for the first entry and joined below it.
    pub path: String,
    /// Whether the entry is a directory; a symlink is not followed.
    pub is_dir: bool,
}

/// Walks a tree in lexical order, parents first, as `filepath.WalkDir` does.
pub(crate) fn walk(root: &str) -> Result<Vec<Entry>, String> {
    let meta = fs::symlink_metadata(root).map_err(|e| path_err("lstat", root, &e))?;
    let mut out = vec![Entry {
        path: root.to_string(),
        is_dir: meta.is_dir(),
    }];
    if meta.is_dir() {
        descend(root, &mut out)?;
    }
    Ok(out)
}

/// Appends the entries below one directory.
fn descend(dir: &str, out: &mut Vec<Entry>) -> Result<(), String> {
    let read = fs::read_dir(dir).map_err(|e| path_err("open", dir, &e))?;
    let mut names = Vec::new();
    for item in read {
        let item = item.map_err(|e| path_err("readdirent", dir, &e))?;
        let is_dir = item.file_type().map(|t| t.is_dir()).unwrap_or(false);
        names.push((item.file_name().to_string_lossy().into_owned(), is_dir));
    }
    names.sort();
    for (name, is_dir) in names {
        let path = join(dir, &name);
        out.push(Entry {
            path: path.clone(),
            is_dir,
        });
        if is_dir {
            descend(&path, out)?;
        }
    }
    Ok(())
}
