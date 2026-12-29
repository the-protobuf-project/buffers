//! Walks services and methods, and classifies how each method's messages
//! move: a call, a publication, or a long-running action.

use super::builder::{Builder, Cx, Res, opt};
use super::helpers::doc_of;
use super::walk_enum::last_segment;
use super::{Method, Service};
use crate::capnpid::{derive_type_id, resolve_capnp_id};
use crate::diag::{Diagnostic, Rule};
use crate::ledger::{OrdinalSource, or_default};
use crate::naming::snake_case;
use crate::options::{AnnotationReader, MethodAnnotations, Transport};
use kiln_abi::irv1;

/// Names the AIP standard method a name implies, by prefix and nothing more.
///
/// The service IR next door classifies more thoroughly, but reaching for it
/// would drag in the whole route table, including the conflict analysis that
/// fails a build over two overlapping `google.api.http` templates. That is the
/// right check for a gateway and an unrelated reason for a .capnp file to fail
/// to generate. A proto with no HTTP annotations is the common robotics input,
/// and it must still produce a schema.
pub fn classify_method(name: &str) -> &'static str {
    const PREFIXES: [&str; 11] = [
        "BatchGet",
        "BatchCreate",
        "BatchUpdate",
        "BatchDelete",
        "Get",
        "List",
        "Create",
        "Update",
        "Delete",
        "Undelete",
        "Search",
    ];
    PREFIXES
        .into_iter()
        .find(|p| name.starts_with(p))
        .unwrap_or("Custom")
}

impl Builder<'_> {
    /// Walks one service and resolves the defaults its methods decide.
    pub(super) fn service(&mut self, s: &irv1::Service, cx: &Cx) -> Res<Service> {
        let opts = opt(self.anno.read_service(&s.node.options))?;
        let full = s.node.name.clone();
        let mut methods = Vec::with_capacity(s.methods.len());
        for m in &s.methods {
            methods.push(self.method(m, &full, cx)?);
        }
        // A service with no methods yields no interface: Cap'n Proto accepts an
        // empty one, but emitting it claims a type id for something that can
        // never be called.
        let capnp_interface = opts.capnp_interface.unwrap_or(!methods.is_empty());
        // ROS services need a request and a response, so a service whose methods
        // are all publications has nothing to emit.
        let calls = methods.iter().any(|m| m.transport == Transport::Call);
        Ok(Service {
            capnp_id: resolve_capnp_id(opts.capnp_id, || derive_type_id(&full)),
            name: last_segment(&full).to_string(),
            package: cx.package.to_string(),
            file: cx.path.to_string(),
            doc: if cx.generate {
                doc_of(&s.node.comment)
            } else {
                String::new()
            },
            capnp_interface,
            ros_service: opts.ros_service.unwrap_or(calls),
            erpc_id: opts.erpc_id,
            targets: opts.targets,
            skip: opts.skip,
            methods,
            node: full,
        })
    }

    /// Walks one RPC and classifies how its messages move.
    fn method(&mut self, m: &irv1::Method, parent: &str, cx: &Cx) -> Res<Method> {
        let opts = opt(self.anno.read_method(&m.node.options))?;
        let name = last_segment(&m.node.name).to_string();
        let known = |t: &str| self.messages.contains_key(t).then(|| t.to_string());
        let mut method = Method {
            node: m.node.name.clone(),
            doc: if cx.generate {
                doc_of(&m.node.comment)
            } else {
                String::new()
            },
            parent: parent.to_string(),
            input: known(&m.input),
            output: known(&m.output),
            client_stream: m.client_streaming,
            server_stream: m.server_streaming,
            transport: Transport::Unspecified,
            topic: String::new(),
            ros_name: or_default(&opts.ros_name, &name).to_string(),
            ordinal: opts.ordinal,
            ordinal_source: OrdinalSource::Derived,
            pattern: classify_method(&name).to_string(),
            targets: opts.targets.clone(),
            skip: opts.skip,
            name,
        };
        method.transport = self.resolve_transport(&method, &opts);
        method.topic = or_default(&opts.topic, &snake_case(&method.name)).to_string();
        Ok(method)
    }

    /// Decides how a method's messages move. The declared transport wins;
    /// otherwise a server-streaming method is a publication and everything else
    /// is a call. A client-streaming method has no honest reading in any target
    /// here, so it is reported rather than guessed at.
    fn resolve_transport(&mut self, m: &Method, opts: &MethodAnnotations) -> Transport {
        if m.client_stream {
            let skip = or_default(&self.vocab.method_skip, "the skip option");
            let hint = format!(
                "model the stream as a topic the client publishes to, or exclude the method with {skip}"
            );
            self.report(Diagnostic {
                rule: Rule::Target,
                node: m.node.clone(),
                message: "client streaming has no equivalent in any buffers target; the method is emitted as a call over its input message".into(),
                hint,
            });
        }
        let declared = opts.transport;
        if declared == Transport::Unspecified {
            return if m.server_stream {
                Transport::Topic
            } else {
                Transport::Call
            };
        }
        if declared == Transport::Topic && !m.server_stream {
            self.report(Diagnostic {
                rule: Rule::Lint,
                node: m.node.clone(),
                message: "declared TRANSPORT_TOPIC on a unary method; its response will be published once per call rather than streamed".into(),
                hint: "add the `stream` keyword to the response, or use TRANSPORT_CALL".into(),
            });
        }
        declared
    }
}
