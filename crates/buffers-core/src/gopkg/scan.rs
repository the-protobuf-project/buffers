//! What the rules read from the request: the `go_package` of a file, the
//! made-up mappings and the files in the order protogen reads them.

use super::Scope;
use super::names::base;
use crate::gopath;
use kiln_abi::irv1;
use kiln_abi::plugin::Gen;
use std::collections::HashSet;

/// The number of `go_package` among the options of a file.
const GO_PACKAGE: i32 = 11;

/// Returns the `go_package` of a file of the graph, or "" when it has none.
pub(super) fn go_package(f: &irv1::File) -> String {
    f.node
        .options
        .iter()
        .rev()
        .find(|o| o.number == GO_PACKAGE)
        .map(|o| String::from_utf8_lossy(&o.value).into_owned())
        .unwrap_or_default()
}

/// Splits `path;name` at the first semicolon, as protogen does.
pub(super) fn split(s: &str) -> (&str, &str) {
    s.split_once(';').unwrap_or((s, ""))
}

/// Returns the made-up mappings, file and directory, for the files to generate
/// that declare no `go_package`. A file at the top, or at "/", is named for its
/// own name without `.proto`.
pub(super) fn synthesized(g: &Gen) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    for fd in g.files_to_generate() {
        let name = fd.name();
        let f = file_graph(g, name)?;
        if !go_package(f).is_empty() {
            continue;
        }
        let mut dir = gopath::dir(name);
        if dir == "." || dir == "/" {
            let stem = base(name);
            dir = stem.strip_suffix(".proto").unwrap_or(&stem).into();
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

/// Returns the files the rules look at, in the order they look.
pub(super) fn gather(g: &Gen, scope: Scope) -> Result<Vec<&irv1::File>, String> {
    let mut out = Vec::new();
    let to_generate = g.files_to_generate();
    if scope == Scope::Request || to_generate.is_empty() {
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
