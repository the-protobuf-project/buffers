//! One entry per external compiler: how to find it, how to tell somebody to
//! install it, and how to build its command line.
//!
//! ros and wire are absent on purpose. rosidl generates from a .msg as part of a
//! colcon build, and Wire generates from .proto during a Gradle build; in both the
//! build system owns the invocation, and a subprocess that took it over would be
//! guessing at a workspace it cannot see.

use crate::capnpschema::annotation_import_path;
use crate::error::{Error, go_quote};
use crate::generators::{CAPNP_GENERATORS, FLATC_FLAGS};
use crate::request::{Request, Tool};
use crate::tables::{get, keys};
use crate::tool_installs;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Maps a buffers target to the compiler that consumes its schema.
pub(crate) fn tools() -> &'static BTreeMap<&'static str, Tool> {
    static TOOLS: OnceLock<BTreeMap<&'static str, Tool>> = OnceLock::new();
    TOOLS.get_or_init(|| {
        let mut m = BTreeMap::new();
        m.insert(
            "flatbuffers",
            Tool {
                binary: "flatc",
                install: tool_installs::flatc(),
                args: flatc_args,
                per_file: false,
                version_line: 0,
            },
        );
        m.insert(
            "capnp",
            Tool {
                binary: "capnp",
                install: tool_installs::capnp(),
                args: capnp_args,
                per_file: false,
                version_line: 0,
            },
        );
        m.insert(
            "thrift",
            Tool {
                binary: "thrift",
                install: tool_installs::thrift(),
                args: thrift_args,
                per_file: true,
                version_line: 0,
            },
        );
        // flatc has no C generator, so C goes through flatcc, a separate compiler
        // that only the flatbuffers target uses and only for that one language.
        m.insert(
            FLATCC,
            Tool {
                binary: "flatcc",
                install: tool_installs::flatcc(),
                args: flatcc_args,
                per_file: false,
                version_line: 1,
            },
        );
        // nanopb reads descriptor sets, not the emitted files, so it is started by
        // `run_nanopb` and not by `run`. It is here for its name and its install.
        m.insert(
            NANOPB,
            Tool {
                binary: "nanopb_generator",
                install: tool_installs::nanopb(),
                args: crate::nanopb::args,
                per_file: false,
                version_line: 0,
            },
        );
        m.insert(
            ERPC,
            Tool {
                binary: "erpcgen",
                install: tool_installs::erpc(),
                args: crate::erpc::args,
                per_file: true,
                version_line: 0,
            },
        );
        m
    })
}

/// The key of flatcc in the tool table. It is not a target: a run that asks the
/// flatbuffers target for C is routed to it by `tool_key`.
pub const FLATCC: &str = "flatbuffers-c";

/// The nanopb target, and the key of its generator in the tool table.
pub const NANOPB: &str = "nanopb";

/// The eRPC target, and the key of its generator in the tool table.
pub const ERPC: &str = "erpc";

/// Names the tool that serves a target in a language.
pub(crate) fn tool_key<'a>(target: &'a str, language: &str) -> &'a str {
    if target == "flatbuffers" && language == "c" {
        FLATCC
    } else {
        target
    }
}

/// Builds a flatcc command line: every output kind (`-a`: reader, builder,
/// verifier, the common headers, and the schemas the files include), the schema
/// directory as the include path, and the files as given. flatcc writes every
/// header flat into the output directory and names an include by its base name,
/// so a directory's headers must sit together, which the per-directory plan does.
fn flatcc_args(r: &Request) -> Result<Vec<String>, Error> {
    let mut args: Vec<String> = ["-a", "-I", &r.schema_dir, "-o", &r.out_dir]
        .map(String::from)
        .to_vec();
    args.extend(r.flags.iter().cloned());
    args.extend(r.files.iter().cloned());
    Ok(args)
}

/// Builds a flatc command line.
fn flatc_args(r: &Request) -> Result<Vec<String>, Error> {
    let Some(flag) = get(FLATC_FLAGS, &r.language) else {
        return Err(Error::new(format!(
            "flatc has no generator for {}; it supports: {}",
            go_quote(&r.language),
            keys(FLATC_FLAGS)
        )));
    };
    let mut args: Vec<String> = [flag, "-o", &r.out_dir, "-I", &r.schema_dir]
        .map(String::from)
        .to_vec();
    args.extend(r.flags.iter().cloned());
    args.extend(r.files.iter().cloned());
    Ok(args)
}

/// Builds a capnp command line.
fn capnp_args(r: &Request) -> Result<Vec<String>, Error> {
    let Some(gen_name) = get(CAPNP_GENERATORS, &r.language) else {
        return Err(Error::new(format!(
            "capnp has no generator for {}; it supports: {}",
            go_quote(&r.language),
            keys(CAPNP_GENERATORS)
        )));
    };
    let mut args: Vec<String> = ["compile", "-I", &r.schema_dir].map(String::from).to_vec();
    // Annotation schemas for every language whose block the emitted schema may
    // carry, not only the one being compiled: a file annotated for Go fails to
    // compile as C++ if go.capnp cannot be resolved.
    for lang in &r.annotated {
        if let Some(dir) = annotation_import_path(lang) {
            args.push("-I".to_string());
            args.push(dir);
        }
    }
    // capnp writes output next to the source unless the generator spec carries a
    // directory after a colon.
    args.push("-o".to_string());
    args.push(format!("{gen_name}:{}", r.out_dir));
    args.extend(r.flags.iter().cloned());
    args.extend(r.files.iter().cloned());
    Ok(args)
}

/// Builds a thrift command line, which takes exactly one input file.
fn thrift_args(r: &Request) -> Result<Vec<String>, Error> {
    if r.files.len() != 1 {
        return Err(Error::new(format!(
            "thrift compiles one file per invocation; got {}",
            r.files.len()
        )));
    }
    // -out rather than -o: -o creates a gen-<lang>/ directory beneath the path.
    let mut generator = r.language.clone();
    if !r.options.is_empty() {
        // Options attach to the generator name: `--gen go:package_prefix=...`.
        generator = format!("{generator}:{}", r.options.join(","));
    }
    let mut args: Vec<String> = ["--gen", &generator, "-out", &r.out_dir, "-I", &r.schema_dir]
        .map(String::from)
        .to_vec();
    args.extend(r.flags.iter().cloned());
    args.extend(r.files.iter().cloned());
    Ok(args)
}
