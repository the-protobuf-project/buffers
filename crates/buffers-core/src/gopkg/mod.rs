//! The Go import path rules of protogen, which the Go tool met through its
//! library and the plugin and the command line meet through this module.
//!
//! The Go tool gave every file to generate that declares no `go_package` a
//! made-up one, its directory, as an `M` parameter (SynthesizeGoPackages), and
//! then protogen refused the request when a file's import path was missing or
//! invalid, or when two files of one import path disagreed on the package name.
//! Here the `go_package` of a file is read from kiln's graph, as the file's
//! option number 11, and the same rules give the same texts.

/// Go's `path.Base` and protobuf-go's name sanitising.
pub mod names;
mod scan;

use crate::diag::go_quote;
use kiln_abi::plugin::Gen;
use names::{base, go_sanitized};
use scan::{gather, go_package, split, synthesized};
use std::collections::{BTreeMap, HashMap};

/// Which files of the request the rules look at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// The files to generate and what they import, each after its imports, as
    /// protogen orders them; every file when none is to be generated.
    Imports,
    /// Every file of the request, in the request's order, as protogen reads
    /// `ProtoFile`.
    Request,
}

/// How a caller uses the rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rules {
    /// The files the rules look at.
    pub scope: Scope,
}

impl Rules {
    /// The plugin's use, and the command line's for a descriptor set: the files
    /// to generate and their imports.
    pub const PLUGIN: Rules = Rules {
        scope: Scope::Imports,
    };
    /// The command line's use: every file of the request.
    pub const COMMAND: Rules = Rules {
        scope: Scope::Request,
    };
}

/// Where protogen sends a user to read about Go packages.
const DOC_URL: &str = "https://protobuf.dev/reference/go/go-generated#package";

/// Refuses the request as protogen does. `mappings` are the user's `M`
/// parameters, which come after the made-up ones and so win over them.
pub fn check(g: &Gen, mappings: &[(String, String)], rules: Rules) -> Result<(), String> {
    let mut imports: HashMap<String, String> = HashMap::new();
    let mut names: HashMap<String, String> = HashMap::new();
    for (file, value) in synthesized(g)?.iter().chain(mappings) {
        let (path, name) = split(value);
        if !name.is_empty() {
            names.insert(file.clone(), name.into());
        }
        if !path.is_empty() {
            imports.insert(file.clone(), path.into());
        }
    }
    for f in gather(g, rules.scope)? {
        let file = &f.node.name;
        let declared = go_package(f);
        let (path, name) = split(&declared);
        if imports.get(file).is_none_or(String::is_empty) && !path.is_empty() {
            imports.insert(file.clone(), path.into());
        }
        if names.get(file).is_none_or(String::is_empty) && !name.is_empty() {
            names.insert(file.clone(), name.into());
        }
        let chosen = imports.get(file).cloned().unwrap_or_default();
        if chosen.is_empty() {
            return Err(format!(
                "unable to determine Go import path for {}\n\nPlease specify either:\n\t• a \"go_package\" option in the .proto source file, or\n\t• a \"M\" argument on the command line.\n\nSee {DOC_URL} for more information.\n",
                go_quote(file)
            ));
        }
        if !chosen.contains('.') && !chosen.contains('/') {
            return Err(format!(
                "invalid Go import path {} for {}\n\nThe import path must contain at least one period ('.') or forward slash ('/') character.\n\nSee {DOC_URL} for more information.\n",
                go_quote(&chosen),
                go_quote(file)
            ));
        }
        if names.get(file).is_none_or(String::is_empty) {
            let from = if path.is_empty() {
                chosen.as_str()
            } else {
                path
            };
            names.insert(file.clone(), go_sanitized(&base(from)));
        }
    }
    consistent(&imports, &names)
}

/// Checks that every file of one import path has the same package name. Go
/// visits the paths and the files in the order of a map, so which pair it
/// reports is not fixed; here the paths and the files are sorted.
fn consistent(
    imports: &HashMap<String, String>,
    names: &HashMap<String, String>,
) -> Result<(), String> {
    let mut groups: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (file, path) in imports {
        if names.contains_key(file) {
            groups.entry(path).or_default().push(file);
        }
    }
    for (path, mut files) in groups {
        files.sort_unstable();
        for other in &files[1..] {
            let (a, b) = (&names[files[0]], &names[*other]);
            if a != b {
                return Err(format!(
                    "Go package {} has inconsistent names {a} ({}) and {b} ({other})",
                    go_quote(path),
                    files[0]
                ));
            }
        }
    }
    Ok(())
}
