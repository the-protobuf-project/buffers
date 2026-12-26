//! Decoding of buffers.v1 and google.api options from kiln IR option bytes; the annotation model.
//!
//! An IR node lists its options as (name, number, value), the value being the
//! protobuf encoding of the option. [`Reader`] picks the buffers.v1 extension
//! 53000-53007 off such a list and turns it into the annotation model of
//! protokit's `buffers` package: [`FileAnnotations`] and its siblings, which
//! hold plain Rust values and the enums of [`vocab`], and nothing of the
//! generated types. An option that is absent gives the default of its type.
//!
//! The oneof option (53005) is not in the IR; [`oneof_from_bytes`] decodes
//! it from the bytes the graph package gets from the descriptors.

/// The google.api reads: field_behavior, resource and resource_reference.
pub mod aip;
mod error;
/// The annotation structs of each node kind.
pub mod model;
mod reader;
/// The neutral enums and their conversions.
pub mod vocab;

pub use error::{OptionError, decode, option_bytes};
pub use model::{
    EnumAnnotations, EnumValueAnnotations, FieldAnnotations, FileAnnotations, MessageAnnotations,
    MethodAnnotations, OneofAnnotations, Resource, ServiceAnnotations, Vocabulary, spellings,
};
pub use reader::{AnnotationReader, NoAnnotations, Reader, oneof_from_bytes};
pub use vocab::{Behavior, IntWidth, Layout, Transport};
