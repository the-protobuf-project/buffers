//! Prost types of the protos under protobuf/buffers/v1.
//!
//! These types are written by hand, not generated: making them with
//! prost-build would need a build dependency that the crate does not have.
//! The derive is prost's own, reached through `kiln_abi::prost`, and there is
//! one file here for each proto file, with the enums of schema.proto apart:
//! [`schema`] and [`schema_enum`] for schema.proto, [`rpc`] for rpc.proto and
//! [`annotations`] for annotations.proto, which declares only the extension
//! numbers. `scripts/check-pb.sh` checks every field number
//! and every enum number here against what kiln reads from the protos.

/// annotations.proto: the extension numbers.
pub mod annotations;
/// rpc.proto: service and method options.
pub mod rpc;
/// schema.proto: file, message and field options.
pub mod schema;
/// schema.proto: enum and oneof options, `Layout` and `IntWidth`.
pub mod schema_enum;

pub use rpc::{MethodOptions, ServiceOptions, Transport};
pub use schema::{FieldOptions, FileOptions, MessageOptions};
pub use schema_enum::{EnumOptions, EnumValueOptions, IntWidth, Layout, OneofOptions};
