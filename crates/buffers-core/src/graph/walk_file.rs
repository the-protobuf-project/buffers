//! Walks one .proto file into a [`File`], and works out which of its imports
//! actually contribute a type.

use super::builder::{Builder, Cx, Res, opt};
use super::helpers::{go_package, java_package};
use super::{Dependency, File, Service};
use crate::capnpid::{derive_file_id, resolve_capnp_id};
use crate::diag::{Diagnostic, Rule, go_quote};
use crate::ledger::or_default;
use crate::options::AnnotationReader;
use kiln_abi::irv1;
use std::collections::BTreeSet;

/// An import statement as the graph keeps it.
fn dependency(i: &irv1::FileImport) -> Dependency {
    Dependency {
        path: i.path.clone(),
        public: i.public,
    }
}

impl Builder<'_> {
    /// Walks one file of the graph, resolving the per-target names it carries.
    pub(super) fn file(&mut self, f: &irv1::File, generate: bool) -> Res<File> {
        let path = f.node.name.clone();
        let pkg = f.package.clone();
        let opts = opt(self.anno.read_file(&f.node.options))?;
        let (go_import, go_pkg) = go_package(&f.node.options);
        let java = java_package(&f.node.options);
        let file = File {
            path: path.clone(),
            package: pkg.clone(),
            doc: self.gap.file_doc(&path),
            namespace: or_default(&opts.namespace, &pkg).to_string(),
            ros_package: or_default(&opts.ros_package, &pkg.replace('.', "_")).to_string(),
            jvm_package: or_default(&opts.jvm_package, or_default(&java, &pkg)).to_string(),
            go_import,
            go_package: go_pkg,
            capnp_id: resolve_capnp_id(opts.capnp_id, || derive_file_id(&path)),
            identifier: opts.identifier.clone(),
            extension: opts.extension.clone(),
            includes: opts.includes.clone(),
            generate,
            imports: Vec::new(),
            dependencies: f.imports.iter().map(dependency).collect(),
            messages: Vec::new(),
            enums: Vec::new(),
            services: Vec::new(),
        };
        // A FlatBuffers file_identifier is exactly four bytes in the buffer
        // header; flatc rejects anything else, and flatc may not even be installed.
        let id = &file.identifier;
        if generate && !id.is_empty() && id.len() != 4 {
            self.report(Diagnostic {
                rule: Rule::Target,
                node: path,
                message: format!(
                    "file_id {} is {} characters; a FlatBuffers file_identifier is exactly 4",
                    go_quote(id),
                    id.len()
                ),
                hint: "pick a 4-character ASCII tag, or leave file_id empty to emit no identifier"
                    .into(),
            });
        }
        Ok(file)
    }

    /// The services of a generated file. Imported services belong to the module
    /// that emits them: building one would record a dependency's method slots
    /// into this ledger and report on a proto this run has no standing to
    /// comment on.
    pub(super) fn services(&mut self, f: &irv1::File, cx: &Cx) -> Res<Vec<Service>> {
        f.services.iter().map(|s| self.service(s, cx)).collect()
    }

    /// The proto paths the types of a file reference, sorted.
    ///
    /// They are computed from the references rather than copied from the import
    /// list because the two differ: an unused `include` in an emitted .fbs is a
    /// dependency the consumer did not need to take, and a .proto routinely
    /// imports things only its options use.
    pub(super) fn resolve_imports(&self, file: &File) -> Vec<String> {
        let mut seen = BTreeSet::new();
        let mut note = |node: &str| {
            if let Some(path) = self
                .owner
                .get(node)
                .filter(|p| !p.is_empty() && **p != file.path)
            {
                seen.insert(path.clone());
            }
        };
        let mut todo: Vec<&str> = file.messages.iter().map(String::as_str).collect();
        while let Some(node) = todo.pop() {
            let Some(m) = self.messages.get(node) else {
                continue;
            };
            for f in &m.fields {
                for e in [Some(f), f.map_key.as_deref(), f.map_value.as_deref()]
                    .into_iter()
                    .flatten()
                {
                    note(&e.message);
                    note(&e.enum_name);
                }
            }
            todo.extend(m.nested.iter().map(String::as_str));
        }
        for m in file.services.iter().flat_map(|s| &s.methods) {
            for t in [&m.input, &m.output].into_iter().flatten() {
                note(t);
            }
        }
        seen.into_iter().collect()
    }
}
