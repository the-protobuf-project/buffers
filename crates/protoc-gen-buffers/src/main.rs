//! protoc-gen-buffers is a protoc plugin that reads proto descriptors annotated
//! with google.api.* and buffers.v1.* options and writes a serialization schema
//! for one target: FlatBuffers, Cap'n Proto, ROS IDL, Thrift or Square Wire.
//!
//! It is a kiln plugin, and an ordinary protoc plugin, so kiln, protoc and buf
//! all run it:
//!
//! ```text
//! kiln --emit=buffers=gen -C buffers.target=capnp
//! protoc --buffers_out=gen --buffers_opt=target=capnp api.proto
//! ```
//!
//! Under kiln the API graph comes with the request. Under protoc and buf the
//! plugin runs kiln to get it, so kiln must be installed.
//!
//! This is the shell of the plugin: the parameters, the Go import path rules of
//! protoc-gen-go's library, the ordinal ledger file and the way warnings and
//! errors leave the process. The message graph and the targets plug in at
//! [`seam::build_and_render`].

mod generate;
mod gopath;
mod gopkg;
mod lockfile;
mod output;
mod params;
mod run;
mod seam;
#[cfg(test)]
mod tests;

fn main() {
    std::process::exit(run::main_code());
}
