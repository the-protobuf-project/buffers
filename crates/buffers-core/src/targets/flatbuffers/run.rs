//! One render call's mutable state, and the rendering of one `.fbs`.
//!
//! The body is assembled before the header: a substituted well-known type is
//! discovered while projecting a field, and the include line it requires has to
//! sit above the namespace.

use super::prelude::{PRELUDE_PATH, Prelude};
use super::select::{emittable, emittable_enums, fbs_path, split};
use crate::diag::Diagnostic;
use crate::emit::Buf;
use crate::graph::{File, Schema};
use crate::provenance::{self, Comment, Info};
use crate::targets::Request;
use std::collections::BTreeSet;

/// One render call's state.
pub(super) struct Run<'a> {
    /// The graph being rendered.
    pub schema: &'a Schema,
    /// The banner info, with the target set.
    info: Info,
    /// Every substituted record the whole run reached for.
    pub needed: BTreeSet<Prelude>,
    /// The same for the file being rendered, which decides its prelude include.
    pub file_needs: BTreeSet<Prelude>,
    /// The problems found while projecting types.
    pub diags: Vec<Diagnostic>,
}

impl<'a> Run<'a> {
    /// Starts a run over the request's graph.
    pub fn new(req: &Request<'a>) -> Self {
        let mut info = req.info.clone();
        info.target = "flatbuffers".to_string();
        Run {
            schema: req.schema,
            info,
            needed: BTreeSet::new(),
            file_needs: BTreeSet::new(),
            diags: Vec::new(),
        }
    }

    /// Records a diagnostic, ignoring none.
    pub fn collect(&mut self, d: Option<Diagnostic>) {
        self.diags.extend(d);
    }

    /// The file header, naming the .proto the schema came from.
    pub fn banner(&self, proto_path: &str) -> String {
        let mut info = self.info.clone();
        info.source = proto_path.to_string();
        provenance::render(Comment::Slash, &info)
    }

    /// Renders one .fbs, or none when the file has nothing this target emits.
    pub fn file(&mut self, f: &File) -> Option<String> {
        let schema = self.schema;
        let msgs = emittable(schema, f);
        let enums = emittable_enums(schema, f);
        if msgs.is_empty() && enums.is_empty() {
            return None;
        }
        self.file_needs = BTreeSet::new();
        let mut b = Buf::new();
        for e in &enums {
            b.line("");
            self.enum_(&mut b, e);
        }
        // Structs before tables, and structs in dependency order: a struct is
        // laid out inline, so a nested one's size must be known first.
        let (structs, tables) = split(&msgs);
        for m in super::select::topo_sort(&structs) {
            b.line("");
            self.record(&mut b, f, m);
        }
        for m in &tables {
            self.map_entries(&mut b, f, m);
        }
        for m in &tables {
            self.union_types(&mut b, f, m);
        }
        for m in &tables {
            b.line("");
            self.record(&mut b, f, m);
        }
        self.file_footer(&mut b, f, &msgs);

        let mut head = Buf::new();
        head.raw(&self.banner(&f.path));
        head.line("");
        let includes = self.includes(f);
        if !includes.is_empty() {
            for inc in &includes {
                head.linef(format_args!("include {};", crate::diag::go_quote(inc)));
            }
            head.line("");
        }
        head.linef(format_args!("namespace {};", f.namespace));
        head.raw(b.as_str());
        Some(String::from_utf8_lossy(&head.bytes()).into_owned())
    }

    /// Maps the file's proto imports onto .fbs includes. Imports of
    /// google/protobuf/* are dropped: the prelude substitutes those types.
    fn includes(&self, f: &File) -> Vec<String> {
        let mut out: Vec<String> = f
            .imports
            .iter()
            .filter(|i| !i.starts_with("google/protobuf/"))
            .map(|i| fbs_path(i))
            .collect();
        if !self.file_needs.is_empty() {
            out.push(PRELUDE_PATH.to_string());
        }
        out.sort();
        out
    }
}
