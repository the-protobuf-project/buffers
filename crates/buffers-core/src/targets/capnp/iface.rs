//! Renders enums and the RPC surface: an interface per service, and the
//! callback interface a server-streaming method needs.

use super::names::{enumerant, member, type_name};
use super::run::{Run, Sink};
use super::select::allows;
use crate::capnpid::derive_type_id;
use crate::emit::Buf;
use crate::graph::{Enum, File, IntWidthExt, Method, Service};
use crate::wellknown::WellKnown;

impl Run<'_> {
    /// Renders a proto enum.
    pub fn enum_(&mut self, b: &mut Buf, e: &Enum) {
        b.doc("#", &e.doc);
        if e.underlying.bits() != 16 {
            b.linef(format_args!(
                "# (buffers.v1.enumeration).underlying asked for {} bits. A Cap'n Proto enum is",
                e.underlying.bits()
            ));
            b.line("# always 16, with no way to declare otherwise; the narrowing is honoured by");
            b.line("# the FlatBuffers target only.");
        }
        if e.bit_flags {
            b.line(
                "# Declared (bit_flags). Cap'n Proto has no bitmask enum; the values are emitted",
            );
            b.line("# as ordinary enumerants and a reader must not treat them as bit positions.");
        }
        // Enumerants are positional, so they come in ordinal order rather than
        // proto declaration order.
        let mut values: Vec<_> = e.values.iter().filter(|v| !v.skip).collect();
        values.sort_by_key(|v| v.ordinal);
        let open = format!(
            "enum {} @0x{:016x} {{",
            type_name(&e.name),
            derive_type_id(&e.node)
        );
        b.block(&open, "}", |b| {
            for v in values {
                b.doc("#", &v.doc);
                b.linef(format_args!(
                    "{} @{};",
                    enumerant(&e.name, &v.name),
                    v.ordinal
                ));
            }
        });
    }

    /// Renders a proto service as an interface.
    pub fn iface(&mut self, b: &mut Buf, f: &File, s: &Service) {
        b.doc("#", &s.doc);
        let open = format!("interface {} @0x{:016x} {{", type_name(&s.name), s.capnp_id);
        b.block(&open, "}", |b| {
            for (i, m) in s.methods.iter().enumerate() {
                if m.skip || !allows(&m.targets) {
                    b.linef(format_args!(
                        "# {} is excluded from this target; this holds its ordinal.",
                        m.name
                    ));
                    b.linef(format_args!("excluded{i} @{} () -> ();", m.ordinal));
                    continue;
                }
                if i > 0 {
                    b.line("");
                }
                self.method(b, f, m);
            }
        });
    }

    /// Whether a message of the graph is `google.protobuf.Empty`.
    fn is_empty_message(&self, name: &str) -> bool {
        self.schema
            .message(name)
            .is_some_and(|m| m.well_known == WellKnown::Empty)
    }

    /// Renders one RPC.
    fn method(&mut self, b: &mut Buf, f: &File, m: &Method) {
        b.doc("#", &m.doc);
        if m.pattern != "Custom" {
            b.linef(format_args!(
                "# AIP-{} standard method.",
                aip_number(&m.pattern)
            ));
        }
        let mut params = String::from("()");
        if let Some(input) = m.input.as_deref().filter(|n| !self.is_empty_message(n)) {
            params = format!("(request :{})", self.qualify(input, f));
        }
        // A server-streaming method has no direct form. The idiom is to pass a
        // capability the callee pushes to, so the stream becomes a parameter.
        if m.server_stream {
            let sink = format!("{}Sink", type_name(&m.name));
            let element = match &m.output {
                Some(o) => self.qualify(o, f),
                None => "Void".to_string(),
            };
            self.sinks.push(Sink {
                name: sink.clone(),
                id: derive_type_id(&format!("{}.sink", m.node)),
                element,
                method: m.name.clone(),
            });
            b.line("# Server streaming. Cap'n Proto RPC has no streaming return, so the stream is");
            let topic = crate::diag::go_quote(&m.topic);
            b.linef(format_args!(
                "# a capability the caller supplies and the callee pushes to. Topic: {topic}."
            ));
            let inner = params.strip_prefix('(').unwrap_or(&params);
            let mut inner = inner.strip_suffix(')').unwrap_or(inner).to_string();
            if !inner.is_empty() {
                inner.push_str(", ");
            }
            b.linef(format_args!(
                "{} @{} ({inner}sink :{sink}) -> ();",
                member(&m.name),
                m.ordinal
            ));
            return;
        }
        let mut results = String::from("()");
        if let Some(out) = m.output.as_deref().filter(|n| !self.is_empty_message(n)) {
            results = format!("(response :{})", self.qualify(out, f));
        }
        b.linef(format_args!(
            "{} @{} {params} -> {results};",
            member(&m.name),
            m.ordinal
        ));
    }

    /// Renders the callback interface a streaming method needs.
    pub fn sink_interface(b: &mut Buf, s: &Sink) {
        b.linef(format_args!(
            "# Stream sink for {}. The caller implements it; the callee calls push once",
            s.method
        ));
        b.line("# per element and done when the stream ends. Returning from push is the");
        b.line("# backpressure signal: the callee should await it before pushing again.");
        let open = format!("interface {} @0x{:016x} {{", s.name, s.id);
        b.block(&open, "}", |b| {
            b.linef(format_args!("push @0 (value :{}) -> ();", s.element));
            b.line("done @1 () -> ();");
        });
    }
}

/// The AIP that defines a classified method pattern, for the one-line note on
/// each standard method. An unknown pattern is 136, as in Go.
fn aip_number(pattern: &str) -> &'static str {
    match pattern {
        "Get" => "131",
        "List" => "132",
        "Create" => "133",
        "Update" => "134",
        "Delete" => "135",
        "BatchGet" => "231",
        "BatchCreate" => "233",
        "BatchUpdate" => "234",
        "BatchDelete" => "235",
        "Undelete" => "164",
        _ => "136",
    }
}
