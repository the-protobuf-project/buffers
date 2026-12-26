//! Corrects the references between flatc's Dart files.
//!
//! flatc names a file it imports by its base name alone, `./NAME`, as if every
//! file were in one directory. The output mirrors the source tree, so an import
//! of a file in another directory points at nothing. And it imports another
//! namespace under an alias, `common_v1`, but names that namespace's enums
//! `common.v1.Color` all the same, which Dart does not parse.

use crate::error::{Error, io_text};
use crate::fsx::write_file;
use crate::gopath::{clean, join};
use crate::request::Request;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

/// Whether the output of a target in a language needs its imports corrected.
pub fn dart_imports_need_fixing(target: &str, language: &str) -> bool {
    target == "flatbuffers" && language == "dart"
}

/// Rewrites, in the output directories of `requests` (the runs of one plan), the
/// enum names of other namespaces to the alias they are imported under, and
/// each import of a file that is not beside the importer but in another of these
/// directories. An import that already resolves, and one that more than one
/// directory could answer, stay as flatc wrote them. Returns the number of files
/// changed.
pub fn fix_dart_imports(requests: &[Request]) -> Result<usize, Error> {
    let mut homes: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for r in requests {
        let dir = clean(&r.out_dir);
        for name in dart_files(&dir)? {
            homes.entry(name).or_default().insert(dir.clone());
        }
    }
    let mut changed = 0;
    for (name, dirs) in &homes {
        for dir in dirs {
            let path = join(dir, name);
            let text = fs::read_to_string(&path)
                .map_err(|e| Error::new(format!("open {path}: {}", io_text(&e))))?;
            let fixed: String = text
                .split_inclusive('\n')
                .map(|line| fix_line(line, dir, &homes).unwrap_or_else(|| line.to_string()))
                .collect();
            let fixed = use_aliases(&fixed);
            if fixed != text {
                write_file(&path, fixed.as_bytes()).map_err(Error::new)?;
                changed += 1;
            }
        }
    }
    Ok(changed)
}

/// The names of the Dart files flatc wrote directly in a directory.
fn dart_files(dir: &str) -> Result<Vec<String>, Error> {
    let wrong = |e: &std::io::Error| Error::new(format!("open {dir}: {}", io_text(e)));
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| wrong(&e))? {
        let name = entry.map_err(|e| wrong(&e))?.file_name();
        let name = name.to_string_lossy();
        if name.ends_with("_generated.dart") {
            out.push(name.into_owned());
        }
    }
    Ok(out)
}

/// The corrected form of an import line of a file in `dir`; None leaves it.
fn fix_line(line: &str, dir: &str, homes: &BTreeMap<String, BTreeSet<String>>) -> Option<String> {
    let (name, rest) = line.strip_prefix("import './")?.split_once('\'')?;
    let dirs = homes.get(name)?;
    if dirs.contains(dir) || dirs.len() != 1 {
        return None;
    }
    let home = dirs.first()?;
    Some(format!("import '{}/{name}'{rest}", relative(dir, home)))
}

/// Spells every name of an imported namespace with its alias. flatc makes the
/// alias from the namespace, a dot becoming an underscore, and puts the
/// namespace in the name of the file: `BASE_NAMESPACE_generated.dart`.
fn use_aliases(text: &str) -> String {
    let mut names: Vec<(String, String)> = Vec::new();
    for line in text.lines().filter(|l| l.starts_with("import '.")) {
        let Some((path, alias)) = line.split_once("' as ") else {
            continue;
        };
        let alias = alias.trim_end_matches(';');
        let stem = path.trim_end_matches("_generated.dart");
        let Some(at) = stem.len().checked_sub(alias.len()) else {
            continue;
        };
        if let Some(namespace) = stem.get(at..).filter(|n| n.replace('.', "_") == alias)
            && namespace.contains('.')
        {
            names.push((format!("{namespace}."), format!("{alias}.")));
        }
    }
    // The longer first: `a.v1` also starts the names of `a.v1.sub`.
    names.sort_by_key(|(n, _)| std::cmp::Reverse(n.len()));
    text.split_inclusive('\n')
        .map(|line| {
            let code = line.trim_start();
            if ["//", "import ", "library "]
                .iter()
                .any(|p| code.starts_with(p))
            {
                return line.to_string();
            }
            names
                .iter()
                .fold(line.to_string(), |l, (n, a)| respell(&l, n, a))
        })
        .collect()
}

/// Replaces `from` by `to` where it starts a name: not inside a longer name, and
/// not at the start of a string.
fn respell(line: &str, from: &str, to: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find(from) {
        let before = rest[..at]
            .chars()
            .next_back()
            .or_else(|| out.chars().next_back());
        let inside = before.is_some_and(|c| c.is_alphanumeric() || "_.$'\"".contains(c));
        out.push_str(&rest[..at]);
        out.push_str(if inside { from } else { to });
        rest = &rest[at + from.len()..];
    }
    out.push_str(rest);
    out
}

/// The way from one directory to another, both cleaned and below one root.
fn relative(from: &str, to: &str) -> String {
    let split = |p: &str| -> Vec<String> {
        p.split('/')
            .filter(|s| !s.is_empty() && *s != ".")
            .map(String::from)
            .collect()
    };
    let (from, to) = (split(from), split(to));
    let same = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts = vec!["..".to_string(); from.len() - same];
    parts.extend_from_slice(&to[same..]);
    if parts.first().is_none_or(|p| p != "..") {
        parts.insert(0, ".".to_string());
    }
    parts.join("/")
}
