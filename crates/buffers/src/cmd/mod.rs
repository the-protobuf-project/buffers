//! The commands: what each one does once its flags are read.

/// Drives the compilers over what a run emitted.
pub mod compile;
mod compile_erpc;
/// Describes what moved between two ledgers.
pub mod difflock;
/// `buffers doctor`.
pub mod doctor;
/// Files and directories as Go's `os` package makes them.
pub mod fsio;
/// `buffers generate`.
pub mod generate;
/// Go's path joining.
pub mod gopath;
/// `buffers init`.
pub mod init;
/// The languages each target lists.
pub mod langtable;
mod optional;
/// What a run writes: files, the ledger and diagnostics.
pub mod output;
/// Picks the config entries a `--target` names.
pub mod select;
/// `buffers targets`.
pub mod targets;
/// `buffers verify`.
pub mod verify;
/// Reports of results that are degraded but still produced.
pub mod warnings;
