//! One render's mutable state, and the rendering of one file.

use super::prelude::Prelude;
use super::select::{emittable_services, flatten_enums, flatten_messages, live_oneofs};
use crate::diag::Diagnostic;
use crate::emit::Buf;
use crate::graph::{File, Schema};
use crate::provenance::Info;
use std::collections::{BTreeMap, BTreeSet};

/// One render's state: nothing in it survives the call.
pub(super) struct Run<'a> {
    /// The graph being rendered.
    pub(super) schema: &'a Schema,
    /// The provenance stamped into every banner.
    pub(super) info: Info,
    /// The substituted records the whole run reached for, which decide what the
    /// prelude holds.
    pub(super) needed: BTreeSet<Prelude>,
    /// The same for the file being rendered, which decides whether it includes
    /// the prelude.
    pub(super) file_needs: BTreeSet<Prelude>,
    /// The imports of the current file, keyed by proto path, with the prefix
    /// Thrift references their types through.
    pub(super) includes: BTreeMap<String, String>,
    /// The problems found while projecting.
    pub(super) diags: Vec<Diagnostic>,
}

impl<'a> Run<'a> {
    /// A run over a graph, for the given provenance.
    pub(super) fn new(schema: &'a Schema, info: Info) -> Self {
        Run {
            schema,
            info,
            needed: BTreeSet::new(),
            file_needs: BTreeSet::new(),
            includes: BTreeMap::new(),
            diags: Vec::new(),
        }
    }

    /// Renders one .thrift, or nothing when the file has nothing this target
    /// emits. Declarations come out in the order the proto declares them.
    pub(super) fn file(&mut self, f: &File) -> Option<String> {
        let s = self.schema;
        let (msgs, enums, svcs) = (
            flatten_messages(s, f),
            flatten_enums(s, f),
            emittable_services(f),
        );
        if msgs.is_empty() && enums.is_empty() && svcs.is_empty() {
            return None;
        }
        self.file_needs = BTreeSet::new();
        self.includes = self.assign_includes(f);
        self.report_collisions(f);

        let mut b = Buf::new();
        for e in enums {
            b.line("");
            self.enum_(&mut b, e);
        }
        for m in msgs {
            for one in live_oneofs(m) {
                b.line("");
                self.union(&mut b, f, m, one);
            }
            b.line("");
            self.struct_of(&mut b, f, m);
        }
        for svc in svcs {
            b.line("");
            self.service(&mut b, f, svc);
        }

        // The header is assembled last: which files this one includes depends on
        // which substitutions the body reached for.
        let mut head = Buf::new();
        head.raw(&self.banner(&f.path));
        head.line("");
        self.namespaces(&mut head, f);
        let lines = self.include_lines();
        if !lines.is_empty() {
            head.line("");
            for line in &lines {
                head.line(line);
            }
        }
        head.raw(b.as_str());
        Some(String::from_utf8_lossy(&head.bytes()).into_owned())
    }

    /// The per-language package declarations: `namespace *` for every generator,
    /// and the two overrides a proto can say.
    fn namespaces(&self, b: &mut Buf, f: &File) {
        let def = if f.namespace.is_empty() {
            &f.package
        } else {
            &f.namespace
        };
        if !def.is_empty() {
            b.line(&format!("namespace * {def}"));
        }
        if !f.jvm_package.is_empty() {
            b.line(&format!("namespace java {}", f.jvm_package));
        }
        if !f.go_package.is_empty() {
            b.line(&format!("namespace go {}", f.go_package));
        }
    }
}
