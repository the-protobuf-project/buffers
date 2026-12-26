//! Binds each imported proto file to a `using` alias.
//!
//! Cap'n Proto has no implicit cross-file scope: a type in another file is only
//! reachable through an alias the importing file declares, so every reference to
//! one is qualified by a name this file invents.

use super::names::type_name;
use super::prelude::{PRELUDE_ALIAS, PRELUDE_PATH};
use super::run::Run;
use super::select::{base, capnp_path, ext};
use crate::gopath;
use crate::graph::File;
use std::collections::BTreeMap;

impl Run<'_> {
    /// Binds each imported proto file to a `using` name: the file's base name in
    /// PascalCase. Two imports whose base names collide are told apart by the
    /// parent directory, so the alias stays derived rather than a counter.
    pub fn assign_aliases(&self, f: &File) -> BTreeMap<String, String> {
        let mut imports: Vec<&String> = f
            .imports
            .iter()
            .filter(|i| !i.starts_with("google/protobuf/")) // substituted by the prelude
            .collect();
        imports.sort();

        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for imp in &imports {
            *counts.entry(base_alias(imp)).or_default() += 1;
        }
        let mut out = BTreeMap::new();
        for imp in imports {
            let mut alias = base_alias(imp);
            if counts.get(&alias).is_some_and(|n| *n > 1) {
                alias = type_name(base(&gopath::dir(imp))) + &alias;
            }
            out.insert(imp.clone(), alias);
        }
        out
    }

    /// The `using` name bound to another file.
    pub fn alias_for(&self, path: &str) -> String {
        match self.aliases.get(path) {
            Some(alias) => alias.clone(),
            None => base_alias(path),
        }
    }

    /// The import lines, including the prelude when the body needed it.
    pub fn usings(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .aliases
            .iter()
            .map(|(p, a)| format!("using {a} = import \"/{}\";", capnp_path(p)))
            .collect();
        if !self.file_needs.is_empty() {
            out.push(format!(
                "using {PRELUDE_ALIAS} = import \"/{PRELUDE_PATH}\";"
            ));
        }
        out.sort();
        out
    }
}

/// An alias derived from a proto path's base name.
fn base_alias(proto_path: &str) -> String {
    let b = base(proto_path);
    type_name(b.strip_suffix(ext(proto_path)).unwrap_or(b))
}
