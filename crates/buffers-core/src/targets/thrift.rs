//! The Thrift target. Not written yet: replace this file with the directory
//! `thrift/mod.rs`, which keeps the public `render`.

use super::{Rendered, Request, not_implemented};

/// Renders the graph as Thrift files. Until the target is written it answers
/// that it is not implemented.
pub fn render(_req: &Request<'_>) -> Rendered {
    Err(not_implemented("thrift"))
}
