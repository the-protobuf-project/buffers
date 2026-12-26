//! One render's mutable state, and the rendering of one file.
//!
//! The state is per run, never shared: nothing survives a render, so two
//! renders cannot interleave their alias tables and prelude bookkeeping.

use super::names::cxx_namespace;
use super::prelude::Prelude;
use super::select::{emittable_services, top_level, top_level_enums};
use crate::diag::{Diagnostic, go_quote};
use crate::emit::Buf;
use crate::graph::{File, Schema};
use crate::provenance::{Comment, Info, render as banner};
use crate::targets::Request;
use std::collections::{BTreeMap, BTreeSet};

/// A generated callback interface for a server-streaming method.
pub(super) struct Sink {
    /// The generated interface's name.
    pub name: String,
    /// Its derived Cap'n Proto type id.
    pub id: u64,
    /// The type each pushed value carries.
    pub element: String,
    /// The streaming method it was generated for.
    pub method: String,
}

/// One render's mutable state.
pub(super) struct Run<'a> {
    /// The graph being rendered.
    pub schema: &'a Schema,
    /// The provenance stamped into every banner, with the target set.
    pub info: Info,
    /// The substituted records the whole run reached for.
    pub needed: BTreeSet<Prelude>,
    /// The substituted records the file being rendered reached for.
    pub file_needs: BTreeSet<Prelude>,
    /// The `using` name the current file binds each imported proto path to.
    pub aliases: BTreeMap<String, String>,
    /// The callback interfaces found while rendering a service.
    pub sinks: Vec<Sink>,
    /// The languages whose generators need annotation blocks.
    pub annotations: BTreeSet<String>,
    /// The Go module the generated code lives in; empty omits `$Go.import`.
    pub go_module: &'a str,
    /// The problems found while projecting types.
    pub diags: Vec<Diagnostic>,
}

impl<'a> Run<'a> {
    /// Starts a render of the request.
    pub fn new(req: &Request<'a>) -> Run<'a> {
        let mut info = req.info.clone();
        info.target = "capnp".to_string();
        Run {
            schema: req.schema,
            info,
            needed: BTreeSet::new(),
            file_needs: BTreeSet::new(),
            aliases: BTreeMap::new(),
            sinks: Vec::new(),
            annotations: super::annotations::annotation_set(req.languages, req.lang),
            go_module: req.go_module,
            diags: Vec::new(),
        }
    }

    /// Records a diagnostic, ignoring none so a projection's result can be passed.
    pub fn collect(&mut self, d: Option<Diagnostic>) {
        self.diags.extend(d);
    }

    /// The file header, naming the .proto the schema came from.
    pub fn banner(&self, proto_path: &str) -> String {
        let mut info = self.info.clone();
        info.source = proto_path.to_string();
        banner(Comment::Hash, &info)
    }

    /// Renders one .capnp, or None when the file has nothing this target emits.
    pub fn file(&mut self, f: &File) -> Option<String> {
        let schema = self.schema;
        let msgs = top_level(schema, f);
        let enums = top_level_enums(schema, f);
        let svcs = emittable_services(f);
        if msgs.is_empty() && enums.is_empty() && svcs.is_empty() {
            return None;
        }
        self.file_needs = BTreeSet::new();
        self.aliases = self.assign_aliases(f);
        self.sinks = Vec::new();
        self.warn_enum_only_go(f, msgs.len(), enums.len(), svcs.len());
        self.warn_interfaces_for_java(f, &svcs);

        let mut b = Buf::new();
        for e in enums {
            b.line("");
            self.enum_(&mut b, e);
        }
        for m in msgs {
            b.line("");
            self.struct_of(&mut b, f, m);
        }
        for s in svcs {
            b.line("");
            self.iface(&mut b, f, s);
        }
        for s in std::mem::take(&mut self.sinks) {
            b.line("");
            Self::sink_interface(&mut b, &s);
        }

        // The header is assembled last: which files it imports depends on which
        // substitutions the body reached for.
        let mut head = Buf::new();
        head.linef(format_args!("@0x{:016x};", f.capnp_id));
        head.line("");
        head.raw(&self.banner(&f.path));
        head.line("");
        head.line("using Cxx = import \"/capnp/c++.capnp\";");
        let ns = go_quote(&cxx_namespace(&f.namespace));
        head.linef(format_args!("$Cxx.namespace({ns});"));
        self.annotation_header(&mut head, f);
        let using = self.usings();
        if !using.is_empty() {
            head.line("");
            for u in using {
                head.line(&u);
            }
        }
        head.raw(b.as_str());
        Some(finish(&head))
    }
}

/// The text with exactly one newline at the end.
pub(super) fn finish(b: &Buf) -> String {
    String::from_utf8_lossy(&b.bytes()).into_owned()
}
