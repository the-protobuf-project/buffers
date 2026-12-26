//! Binds each imported proto file to the prefix Thrift references its types
//! through: the included file's base name, not any namespace it declares.

use super::prelude::PRELUDE_PATH;
use super::run::Run;
use super::select::{ext, thrift_path};
use crate::diag::{Diagnostic, Rule, go_quote};
use crate::graph::File;
use std::collections::{BTreeMap, BTreeSet};

/// The prefix Thrift binds an include to: the file's base name without its
/// extension.
pub(super) fn include_prefix(proto_path: &str) -> String {
    let thrift = thrift_path(proto_path);
    let base = thrift.rsplit('/').next().unwrap_or(&thrift);
    base[..base.len() - ext(base).len()].to_string()
}

impl Run<'_> {
    /// The imports this file will include, keyed by proto path. The
    /// `google/protobuf/` files are left out: the prelude substitutes their types.
    pub(super) fn assign_includes(&mut self, f: &File) -> BTreeMap<String, String> {
        let out: BTreeMap<String, String> = f
            .imports
            .iter()
            .filter(|imp| !imp.starts_with("google/protobuf/"))
            .map(|imp| (imp.clone(), include_prefix(imp)))
            .collect();
        self.check_prefixes(f, &out);
        self.check_emitted(f, &out);
        out
    }

    /// The prefix bound to another file's types.
    pub(super) fn prefix_for(&self, path: &str) -> String {
        match self.includes.get(path) {
            Some(prefix) => prefix.clone(),
            None => include_prefix(path),
        }
    }

    /// The include statements, plus the prelude's when the body reached for a
    /// substituted type, sorted.
    pub(super) fn include_lines(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .includes
            .keys()
            .map(|p| format!("include {}", go_quote(&thrift_path(p))))
            .collect();
        if !self.file_needs.is_empty() {
            out.push(format!("include {}", go_quote(PRELUDE_PATH)));
        }
        out.sort();
        out
    }

    /// Reports two includes competing for one prefix: every reference through the
    /// shadowed one would silently resolve in the other.
    fn check_prefixes(&mut self, f: &File, includes: &BTreeMap<String, String>) {
        let mut by_prefix: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (p, prefix) in includes {
            by_prefix.entry(prefix).or_default().push(p);
        }
        for (prefix, paths) in by_prefix.into_iter().filter(|(_, p)| p.len() > 1) {
            self.diags.push(Diagnostic {
                rule: Rule::Target,
                node: f.path.clone(),
                message: format!(
                    "{} both include as {}; Thrift scopes an include by its file name, \
                     so one shadows the other",
                    paths.join(" and "),
                    go_quote(prefix)
                ),
                hint: "rename one of the .proto files \u{2014} the base name is the Thrift namespace here, and \
                       the directory above it does not disambiguate"
                    .to_string(),
            });
        }
    }

    /// Reports an include naming a file this run does not write.
    fn check_emitted(&mut self, f: &File, includes: &BTreeMap<String, String>) {
        let emitted: BTreeSet<&str> = self.schema.files.iter().map(|g| g.path.as_str()).collect();
        for p in includes.keys().filter(|p| !emitted.contains(p.as_str())) {
            self.diags.push(Diagnostic {
                rule: Rule::Target,
                node: f.path.clone(),
                message: format!(
                    "includes {}, which this run does not generate",
                    go_quote(&thrift_path(p))
                ),
                hint: format!(
                    "add {p} to the files being generated from, or the emitted schema will \
                     not compile"
                ),
            });
        }
    }
}
