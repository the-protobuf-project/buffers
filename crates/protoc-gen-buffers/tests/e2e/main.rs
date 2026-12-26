//! End-to-end tests of the plugin: the built binary runs under kiln, as it does
//! for a user, on the example protos and on small protos written by the tests.
//!
//! Each module ports one group of the Go tests of `plugin/factory/registry`:
//!
//! - `golden`: every target against its recorded files, and two runs against
//!   each other.
//! - `agreement`: one ordinal per field across targets, and the ledger round trip.
//! - `style`: no separator comments and no to-do markers in generated files.
//! - `nullvalue`: `google.protobuf.NullValue` in every target.
//! - `toolchain`: the real `flatc`, `capnp` and `thrift` accept the schemas.
//! - `generated`, `generated_thrift`, `generated_ts`: the language code the
//!   compilers write is itself compiled.
//!
//! kiln is found by the `KILN` variable, else on `PATH`. A compiler that is not
//! on `PATH` skips its test with one line, unless `BUFFERS_REQUIRE_TOOLCHAINS=1`
//! makes that a failure. Nothing is written into the repository.

mod agreement;
mod compare;
mod drive;
mod generated;
mod generated_thrift;
mod generated_ts;
mod golden;
mod harness;
mod nullvalue;
mod style;
mod toolchain;
mod tools;
