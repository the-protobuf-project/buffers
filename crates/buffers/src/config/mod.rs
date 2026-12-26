//! Reads buffers.yaml, the command line's configuration.
//!
//! The protoc plugin has no configuration file; the command line does, because
//! it compiles protos itself and renders several targets in one pass. Paths in a
//! loaded [`Config`] are resolved against the directory of the file they came
//! from.

mod decode;
mod error;
mod gopath;
mod load;
mod model;
mod paths;
mod starter;
#[cfg(test)]
mod tests;
mod validate;

pub use error::ConfigError;
pub use load::load;
pub use model::{Config, Entry, Proto};
pub use starter::STARTER;

/// The only config schema version this build understands.
pub const VERSION: &str = "v1";

/// The conventional config file name.
pub const FILE_NAME: &str = "buffers.yaml";
