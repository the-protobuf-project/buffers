//! Renders a proto service as a Thrift service. A Thrift function is dispatched
//! by name, so no slot is kept for a skipped method; streaming has no form here
//! and becomes the unary call it most nearly is, reported.

use super::docs::doc;
use super::names::{ident, type_name};
use super::run::Run;
use super::select::admits;
use crate::diag::{Diagnostic, Rule};
use crate::emit::Buf;
use crate::graph::{File, Method, Service};
use crate::wellknown::WellKnown;

impl Run<'_> {
    /// Renders one service and its methods.
    pub(super) fn service(&mut self, b: &mut Buf, f: &File, s: &Service) {
        doc(b, &s.doc, &[]);
        let open = format!("service {} {{", type_name(&s.node, &s.package));
        b.block(&open, "}", |b| {
            let mut first = true;
            for m in &s.methods {
                if m.skip || !admits(&m.targets) {
                    b.line(&format!(
                        "# {} is excluded from this target. A Thrift function is dispatched by name,",
                        m.name
                    ));
                    b.line("# so nothing holds its place and nothing moves.");
                    continue;
                }
                if !first {
                    b.line("");
                }
                first = false;
                self.method(b, f, m);
            }
        });
    }

    /// Renders one RPC.
    fn method(&mut self, b: &mut Buf, f: &File, m: &Method) {
        let mut notes = Vec::new();
        if m.pattern != "Custom" {
            notes.push(format!("AIP-{} standard method.", aip_number(&m.pattern)));
        }
        notes.extend(self.stream_note(m));
        doc(b, &m.doc, &notes);
        let (ret, params) = (self.return_type(m, f), self.params(m, f));
        b.line(&format!("{ret} {}({params})", ident(&m.name)));
    }

    /// Whether a message of the graph is `google.protobuf.Empty`.
    fn is_empty(&self, name: &Option<String>) -> bool {
        name.as_deref()
            .and_then(|n| self.schema.message(n))
            .is_some_and(|m| m.well_known == WellKnown::Empty)
    }

    /// A method's result: `void` when the proto returns Empty.
    fn return_type(&self, m: &Method, f: &File) -> String {
        match &m.output {
            Some(out) if !self.is_empty(&m.output) => self.qualify(out, f),
            _ => "void".to_string(),
        }
    }

    /// A method's argument list, empty when the proto takes Empty.
    fn params(&self, m: &Method, f: &File) -> String {
        match &m.input {
            Some(input) if !self.is_empty(&m.input) => {
                format!("1: {} request", self.qualify(input, f))
            }
            _ => String::new(),
        }
    }

    /// The caveat a streaming method carries, recording the diagnostic that goes
    /// with it.
    fn stream_note(&mut self, m: &Method) -> Option<String> {
        let side = match (m.client_stream, m.server_stream) {
            (true, true) => "Bidirectional streaming",
            (_, true) => "Server streaming",
            (true, _) => "Client streaming",
            _ => return None,
        };
        self.diags.push(Diagnostic {
            rule: Rule::Target,
            node: m.node.clone(),
            message: format!(
                "{} has no Thrift form \u{2014} Thrift is one request to one response \u{2014} so it \
                 is emitted as a unary call and the generated client returns a single message",
                m.name
            ),
            hint: "carry the stream on a transport that has one, and keep this method for the \
                   request/response half"
                .to_string(),
        });
        Some(format!(
            "{side} in proto. Thrift is request/response and has no stream, so this is a \
             unary call: the client receives one message, not a sequence."
        ))
    }
}

/// The AIP that defines a classified method pattern, for the note on each
/// standard method.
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
