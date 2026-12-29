//! Toolchain drivers, layout fixes, Go file renames and install hints for the
//! buffers targets.
//!
//! This crate drives the external compilers that turn an emitted schema into
//! language code: `flatc` for FlatBuffers, `capnp` for Cap'n Proto, `thrift` for
//! Apache Thrift, `nanopb_generator` for nanopb and `erpcgen` for eRPC. It plans one compiler call per language and directory,
//! fixes the file layout afterwards (Go file renames, staging, TypeScript), knows
//! which languages each target can produce and how to install a missing tool, and
//! words every failure. It does not depend on the message graph.
//!
//! A plugin emits schema and stops; this is the CLI side of that line. A missing
//! compiler is reported as a missing compiler with the install line, and a
//! compiler that runs and fails has its own diagnostics forwarded.

mod capability;
mod capnpschema;
mod capnpts;
mod dartimports;
mod erpc;
mod error;
mod flatcc;
mod flatcc_decl;
mod flatcc_limits;
mod flatcrust;
mod fsx;
mod generators;
mod gofiles;
mod gopath;
mod gostage;
mod install;
mod layout;
mod nanopb;
mod packages;
mod probe;
mod progname;
mod request;
mod run;
mod runtimeloaded;
mod schemafiles;
mod tables;
mod thriftgen;
mod tool_installs;
mod tools;

#[cfg(test)]
mod tests;

pub use capability::{GO_MODULE_FLAG_HINT, flatc_supports_go_module};
pub use capnpts::{capnp_typescript_hint, capnp_typescript_nested_imports};
pub use dartimports::{dart_imports_need_fixing, fix_dart_imports};
pub use error::{Error, NO_TOOLCHAIN};
pub use generators::{available, capnp_generator, capnp_languages};
pub use gofiles::{go_files_need_renaming, rename_go_files};
pub use gostage::run_with_go_rename;
pub use install::{Install, install_for, manager};
pub use layout::{Group, Nesting, group_files, nesting_of, plan};
pub use nanopb::{DescriptorSet, run_nanopb};
pub use packages::{jvm_package_reconcilable, kotlin_honours_jvm_package};
pub use probe::{targets, version};
pub use progname::{has_directory, program_names};
pub use request::{Request, Tool};
pub use run::run;
pub use runtimeloaded::{runtime_loaded, runtime_loaded_for};
pub use schemafiles::{extension, schema_files};
pub use thriftgen::{thrift_generator_names, thrift_generators};
pub use tools::{ERPC, FLATCC, NANOPB};
