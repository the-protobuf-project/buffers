//! The line writer, ported from Go `plugin/factory/target/emit`.
//!
//! What all renderers do the same way: build indented text, and hand finished
//! files back. The Go `Through` sink (which writes into a protoc response) is
//! not here; the plugin layer owns the response.

mod buf;

pub use buf::Buf;

/// Accepts a finished file: its path, relative to the output directory, and its
/// content. An error is a message for the caller to report.
pub type Sink<'a> = dyn FnMut(&str, &[u8]) -> Result<(), String> + 'a;
