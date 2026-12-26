//! The buffers command line, as a library so that tests can reach its modules.

/// Parses the command line, dispatches it and maps failures to exit codes.
pub mod cli;
/// The commands: what each one does once its flags are read.
pub mod cmd;
/// Reads buffers.yaml: the typed model, loader, path resolution and validation.
pub mod config;
/// Go's wording for I/O errors, so that messages match the Go tool.
pub mod goio;
/// The seam between the command line and the pipeline that compiles protos.
pub mod pipeline;
/// Aligned columns, as Go's text/tabwriter lays them out.
pub mod tabs;
