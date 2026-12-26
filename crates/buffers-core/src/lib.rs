//! buffers-core: the parts of buffers that do not depend on a target.
//!
//! This package holds the ordinal ledger (`buffers.lock`) and the diagnostics, plus the protobuf types of `src/pb`,
//! which are written by hand and checked by `scripts/check-pb.sh`, option decoding, naming, line writer, provenance header, well-known types, Cap'n Proto ids, message graph and targets.
//! The ledger is a wire-format promise: a slot, once assigned, must never come
//! out different from what the Go tool gave.

/// Cap'n Proto ids.
pub mod capnpid;
/// Diagnostics: rules, the `strict=` policy, sorting and rendering.
pub mod diag;
/// The line writer.
pub mod emit;
/// Go's wording of I/O errors.
pub mod goio;
/// Go's path rules: clean, join and dir.
pub mod gopath;
/// The Go import path rules of protogen.
pub mod gopkg;
/// Go's `sort.Slice`, which is not stable: the order of equal keys is the one Go gives.
pub mod gosort;
/// The message graph built from kiln IR.
pub mod graph;
/// The ordinal ledger: slot derivation, precedence and `buffers.lock`.
pub mod ledger;
/// Name helpers.
pub mod naming;
/// The one rule of Go's descriptor check that kiln does not enforce (kiln issue #121).
pub mod openenum;
/// Decoding of buffers and google.api options.
pub mod options;
/// Prost types of the buffers protos, written by hand.
pub mod pb;
/// The file header.
pub mod provenance;
/// The five targets.
pub mod targets;
/// The well-known type table.
pub mod wellknown;
