//! protoc-gen-buffers is a kiln plugin. It is an ordinary protoc plugin, so
//! kiln, protoc and buf all run it:
//!
//! ```text
//! kiln --emit=buffers=gen
//! protoc --buffers_out=gen api.proto
//! ```
//!
//! Under kiln the API graph and the facts come with the request. Under protoc
//! and buf the plugin runs kiln to get them, so kiln must be installed.

mod generate;
#[cfg(test)]
mod tests;

use kiln_abi::header;
use kiln_abi::plugin::Options;

/// The plugin's version, written in the header of each file.
const VERSION: &str = "v0.1.0";

/// The editions the plugin supports. The default is proto2 to edition 2024.
fn options() -> Options {
    Options::default()
}

/// Sets up the header of the generated files. The tests call it too, where
/// the program is the test binary, so the header names the plugin.
fn setup() {
    header::set_tool("protoc-gen-buffers");
    header::set_project("github.com/the-protobuf-project/buffers");
}

fn main() {
    setup();
    options().run(generate::generate);
}
