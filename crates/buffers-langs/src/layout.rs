//! Where generated code lands, and how schema files are grouped to get there.

use crate::flatcrust::{FLAGS, is_rust};
use crate::gopath::{clean, dir, join};
use crate::packages::{generator_options, include_flags, package_flags};
use crate::request::Request;
use crate::tables::get;
use std::collections::BTreeMap;

/// How a generator lays out its own output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nesting {
    /// One file per schema in the output directory, any namespace expressed
    /// inside the file.
    NestFlat,
    /// A directory tree built from the schema's namespace.
    NestByNamespace,
}

use Nesting::{NestByNamespace, NestFlat};

/// Records which behaviour each flatc backend has, determined by running flatc
/// and looking at the tree. A language absent from it is treated as flat, the
/// conservative default: mirroring the source tree for a generator that also
/// nests produces a doubled path, which is obvious, while failing to mirror one
/// that does not silently collides files.
///
/// TypeScript nests on both toolchains, and getting it wrong is not cosmetic:
/// mirroring the source tree on top of flatc's own puts the file at
/// sensors/v1/sensors/v1/ and its `../../buffers/...` import resolves against the
/// wrong root (TS2307). capnp already mirrors the schema tree for its own reason.
const NESTING: &[(&str, Nesting)] = &[
    ("go", NestByNamespace),
    ("java", NestByNamespace),
    ("kotlin", NestByNamespace),
    ("kotlin-kmp", NestByNamespace),
    ("python", NestByNamespace),
    ("csharp", NestByNamespace),
    ("php", NestByNamespace),
    ("ts", NestByNamespace),
    ("typescript", NestByNamespace),
    // One module tree for the whole schema (see flatcrust).
    ("rust", NestByNamespace),
    // flatcc writes flat headers named after each schema, like flatc's C++.
    ("c", NestFlat),
    ("cpp", NestFlat),
    ("c++", NestFlat),
    ("swift", NestFlat),
    ("dart", NestFlat),
    ("lobster", NestFlat),
    ("lua", NestFlat),
    ("nim", NestFlat),
];

/// The same for the Apache Thrift compiler, a separate table because the two
/// disagree under names they share: flatc builds a namespace tree for php and
/// thrift writes one flat file per schema.
const THRIFT_NESTING: &[(&str, Nesting)] = &[
    ("go", NestByNamespace),
    ("java", NestByNamespace),
    ("py", NestByNamespace),
    ("netstd", NestByNamespace),
];

/// The languages whose capnp generator builds the source tree itself: capnp hands
/// each plugin the schema's path as given, and the C++ and Rust generators write
/// beneath it. A language not listed keeps the shared answer.
const CAPNP_NESTING: &[(&str, Nesting)] = &[
    ("c++", NestByNamespace),
    ("cpp", NestByNamespace),
    ("rust", NestByNamespace),
];

/// Reports how a target's generator for a language lays out its output.
pub fn nesting_of(target: &str, lang: &str) -> Nesting {
    match target {
        "thrift" => return get(THRIFT_NESTING, lang).unwrap_or(NestFlat),
        "capnp" => {
            if let Some(n) = get(CAPNP_NESTING, lang) {
                return n;
            }
        }
        _ => {}
    }
    get(NESTING, lang).unwrap_or(NestFlat)
}

/// One set of schema files sharing a package, which is to say one source
/// directory. The grouping is by directory because the directory decides the
/// output path.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Group {
    /// The group's directory relative to the schema root, e.g. "sensors/v1".
    /// Empty for schemas at the root.
    pub dir: String,
    /// The schema files in the group, relative to the schema root.
    pub files: Vec<String>,
    /// The schema's declared namespace, e.g. "sensors.v1".
    pub namespace: String,
    /// The package Java and Kotlin output should declare, from the proto's
    /// java_package. Empty leaves flatc's default (the namespace).
    pub jvm_package: String,
    /// The package name Go output should declare, from the proto's go_package
    /// alias. Empty leaves flatc's default.
    pub go_package: String,
    /// The Go module the generated code will live in. Without it flatc writes
    /// cross-package imports as bare namespace paths, which resolve against no
    /// module.
    pub go_module: String,
}

/// Turns a set of groups into the invocations needed to compile them: one per
/// group, because the output directory and the package flags vary per group.
pub fn plan(
    target: &str,
    lang: &str,
    schema_dir: &str,
    out_dir: &str,
    groups: &[Group],
) -> Vec<Request> {
    let mut out = Vec::with_capacity(groups.len());
    for g in groups {
        if g.files.is_empty() {
            continue;
        }
        let mut req = Request {
            target: target.to_string(),
            language: lang.to_string(),
            schema_dir: schema_dir.to_string(),
            out_dir: out_dir.to_string(),
            files: g.files.clone(),
            ..Request::default()
        };
        if nesting_of(target, lang) == NestFlat && !g.dir.is_empty() {
            // Reproduce the source tree, which is what protoc does and what a
            // generator that emits one flat file per schema will not do alone.
            req.out_dir = join(out_dir, &g.dir);
        }
        req.flags = package_flags(target, lang, g);
        req.flags.extend(include_flags(target, lang));
        req.options = generator_options(target, lang, g);
        out.push(req);
    }
    if is_rust(target, lang) {
        return one_run(out);
    }
    out
}

/// Joins the requests of flatc's Rust into one: its `mod.rs` has to declare the
/// types of every schema, and each run writes that file anew.
fn one_run(requests: Vec<Request>) -> Vec<Request> {
    let mut all = requests.into_iter();
    let Some(mut first) = all.next() else {
        return Vec::new();
    };
    first.files.extend(all.flat_map(|r| r.files));
    first.flags = FLAGS.map(String::from).to_vec();
    vec![first]
}

/// Buckets schema files by directory, each bucket sorted.
pub fn group_files(files: &[String]) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for f in files {
        let d = dir(f);
        out.entry(if d == "." { String::new() } else { clean(&d) })
            .or_default()
            .push(f.clone());
    }
    for list in out.values_mut() {
        list.sort();
    }
    out
}
