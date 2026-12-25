//! buffers-core: the parts of buffers that do not depend on a target.
//!
//! This package holds the ordinal ledger (`buffers.lock`) and the diagnostics.
//! The ledger is a wire-format promise: a slot, once assigned, must never come
//! out different from what the Go tool gave.

/// Diagnostics: rules, the `strict=` policy, sorting and rendering.
pub mod diag;
/// The ordinal ledger: slot derivation, precedence and `buffers.lock`.
pub mod ledger;
