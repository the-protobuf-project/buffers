//! Go's wording for I/O errors, so that messages match the Go tool; the
//! wording itself lives in `buffers_core::goio`.

pub use buffers_core::goio::{open_error, read_error, reason};
