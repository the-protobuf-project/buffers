//! Name helpers.
//!
//! `names` ports the casing conversions of the Go package
//! `plugin/factory/target/names`. `protokit` gives the four protokit helpers the
//! buffers code calls (`PascalGo`, `SnakeCase`, `GoFileName`, `Unique`); each is
//! a call into `kiln_abi::naming`, which agrees with protokit on its whole test
//! table (see `tests/naming_protokit.rs`).

mod names;
mod protokit;

pub use names::{camel, pascal, screaming_snake};
pub use protokit::{go_file_name, pascal_go, snake_case, unique};
