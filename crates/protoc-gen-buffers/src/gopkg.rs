//! The Go import path rules of protogen, which the Go plugin met through its
//! library and users meet through this plugin.
//!
//! The Go plugin gave every file to generate that declares no `go_package` a
//! made-up one, its directory, as an `M` parameter (SynthesizeGoPackages), and
//! then protogen refused the request when a file's import path was missing or
//! invalid, or when two files of one import path disagreed on the package name.
//! Here the `go_package` of a file is read from kiln's graph, as the file's
//! option number 11, and the same rules give the same texts.

use crate::gopath;
use buffers_core::diag::go_quote;
use kiln_abi::irv1;
use kiln_abi::plugin::Gen;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Where protogen sends a user to read about Go packages.
const DOC_URL: &str = "https://protobuf.dev/reference/go/go-generated#package";

/// The number of `go_package` among the options of a file.
const GO_PACKAGE: i32 = 11;

/// Returns the `go_package` of a file of the graph, or "" when it has none.
pub(crate) fn go_package(f: &irv1::File) -> String {
    f.node
        .options
        .iter()
        .rev()
        .find(|o| o.number == GO_PACKAGE)
        .map(|o| String::from_utf8_lossy(&o.value).into_owned())
        .unwrap_or_default()
}

/// Splits `path;name` at the first semicolon, as protogen does.
fn split(s: &str) -> (&str, &str) {
    s.split_once(';').unwrap_or((s, ""))
}

/// Returns the made-up mappings, file and directory, for the files to generate
/// that declare no `go_package`. A file at the top, or at "/", is named for its
/// own name without `.proto`.
fn synthesized(g: &Gen) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    for fd in g.files_to_generate() {
        let name = fd.name();
        let f = file_graph(g, name)?;
        if !go_package(f).is_empty() {
            continue;
        }
        let mut dir = gopath::dir(name);
        if dir == "." || dir == "/" {
            let base = gopath::base(name);
            dir = base.strip_suffix(".proto").unwrap_or(&base).into();
        }
        out.push((name.to_owned(), dir));
    }
    Ok(out)
}

/// Returns the graph of a file, which kiln must have sent.
fn file_graph<'a>(g: &'a Gen, name: &str) -> Result<&'a irv1::File, String> {
    match g.ir_file(name) {
        Ok(Some(f)) => Ok(f),
        Ok(None) => Err(format!("kiln sent no graph of {name}")),
        Err(e) => Err(e.to_string()),
    }
}

/// Returns the files to generate and what they import, each after its imports,
/// as protogen orders them. With no file to generate it is every file.
fn gather(g: &Gen) -> Result<Vec<&irv1::File>, String> {
    let mut out = Vec::new();
    let to_generate = g.files_to_generate();
    if to_generate.is_empty() {
        for fd in g.files() {
            out.push(file_graph(g, fd.name())?);
        }
        return Ok(out);
    }
    let mut seen = HashSet::new();
    for fd in to_generate {
        add(g, fd.name(), &mut seen, &mut out)?;
    }
    Ok(out)
}

/// Adds a file after the files it imports. A name the request does not hold is
/// left out.
fn add<'a>(
    g: &'a Gen,
    name: &str,
    seen: &mut HashSet<String>,
    out: &mut Vec<&'a irv1::File>,
) -> Result<(), String> {
    if seen.contains(name) || g.file(name).is_none() {
        return Ok(());
    }
    seen.insert(name.to_owned());
    let f = file_graph(g, name)?;
    for import in &f.imports {
        add(g, &import.path, seen, out)?;
    }
    out.push(f);
    Ok(())
}

/// Refuses the request as protogen does. `mappings` are the user's `M`
/// parameters, which come after the made-up ones and so win over them.
pub(crate) fn check(g: &Gen, mappings: &[(String, String)]) -> Result<(), String> {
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
    for f in gather(g)? {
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
            names.insert(file.clone(), gopath::go_sanitized(&gopath::base(from)));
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
                    "Go package {path} has inconsistent names {a} ({}) and {b} ({other})",
                    files[0]
                ));
            }
        }
    }
    Ok(())
}
