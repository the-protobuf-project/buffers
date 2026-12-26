//! Go's `path/filepath` behaviour that the config text depends on; the rules
//! themselves live in `buffers_core::gopath`.

#[cfg(test)]
pub(crate) use buffers_core::gopath::clean;
pub(crate) use buffers_core::gopath::join;
use std::path::Path;

/// Go's `filepath.Dir`: everything but the last element, `.` when there is none.
pub(crate) fn dir(path: &Path) -> String {
    buffers_core::gopath::dir(&path.to_string_lossy())
}
