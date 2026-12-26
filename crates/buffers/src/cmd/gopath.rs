//! Go's `path/filepath` joining, for the paths the commands print; the rules
//! themselves live in `buffers_core::gopath`.

pub use buffers_core::gopath::{clean, dir};

/// Joins two elements with `/` and cleans the result as `filepath.Join` does:
/// empty elements are dropped, `.` and `..` are folded and no trailing slash
/// remains. Nothing at all gives the empty string.
pub fn join(base: &str, rel: &str) -> String {
    buffers_core::gopath::join(&[base, rel])
}
