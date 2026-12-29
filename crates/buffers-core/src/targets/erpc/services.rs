//! Which services and methods are sent to eRPC, their ids, and their interfaces.

use super::fields::doc;
use super::names::qualified;
use super::{Run, allows};
use crate::emit::Buf;
use crate::graph::{Method, Service};
use crate::naming::snake_case;
use std::collections::BTreeMap;

/// The largest id: eRPC sends each in one byte, and keeps 0 for itself.
const MAX_ID: i32 = 255;

/// A service sent to eRPC, with the methods that are.
pub(super) struct Sent<'a> {
    /// The service.
    pub(super) service: &'a Service,
    /// Its methods without the streaming and the excluded ones; at least one.
    pub(super) methods: Vec<&'a Method>,
}

impl<'a> Run<'a> {
    /// The services with a method to send, in the order of the protos, with their ids
    /// checked.
    pub(super) fn services(&mut self) -> Result<Vec<Sent<'a>>, String> {
        let schema = self.schema;
        let mut sent = Vec::new();
        for service in schema.files.iter().flat_map(|f| &f.services) {
            if service.skip || !allows(&service.targets) {
                continue;
            }
            let mut methods = Vec::new();
            for m in &service.methods {
                if !m.skip && allows(&m.targets) && self.can_send(m) {
                    methods.push(m);
                }
            }
            if !methods.is_empty() {
                sent.push(Sent { service, methods });
            }
        }
        check_ids(&sent)?;
        Ok(sent)
    }

    /// Whether eRPC can carry a method; a warning says why not.
    fn can_send(&mut self, m: &Method) -> bool {
        let hidden = [&m.input, &m.output]
            .into_iter()
            .find(|t| t.as_deref().is_none_or(|t| !self.message_visible(t)));
        if m.client_stream || m.server_stream {
            let text = format!(
                "{} is a stream, and an eRPC call has one request and one response, so the method is left out",
                m.name
            );
            self.warn(&m.node, text, "poll with a unary method, or leave the method out of eRPC with (buffers.v1.method).targets");
        } else if let Some(t) = hidden {
            let text = format!(
                "{} uses {}, which is left out of eRPC, so the method is left out",
                m.name,
                t.as_deref().unwrap_or("a message that is not known")
            );
            self.warn(
                &m.node,
                text,
                "let the message in, or leave the method out too",
            );
        } else {
            return true;
        }
        false
    }

    /// The protos that declare the services, for the banner.
    pub(super) fn sources(&self, sent: &[Sent<'_>]) -> String {
        let mut files: Vec<&str> = sent.iter().map(|s| s.service.file.as_str()).collect();
        files.dedup();
        files.join(", ")
    }

    /// Writes an interface for each service. Each is a group of its own, so erpcgen
    /// gives it files of its own: firmware that serves one and calls another links
    /// the server of the first and the client of the second.
    pub(super) fn interfaces(&mut self, b: &mut Buf, sent: &[Sent<'_>]) -> Result<(), String> {
        for Sent { service, methods } in sent {
            let name = qualified(&service.node);
            self.names.take(&name, &service.node)?;
            b.line("");
            doc(b, &service.doc);
            b.line(&format!(
                "@id({}) @group(\"{}\")",
                service.erpc_id,
                group(service)
            ));
            b.line(&format!("interface {name} {{"));
            b.indent();
            for (i, m) in methods.iter().enumerate() {
                if i > 0 {
                    b.line("");
                }
                self.method(b, m)?;
            }
            b.outdent();
            b.line("}");
        }
        Ok(())
    }

    /// Writes one method. An empty message is not written: it carries nothing.
    fn method(&mut self, b: &mut Buf, m: &Method) -> Result<(), String> {
        let name = qualified(&m.node);
        self.names.take(&name, &m.node)?;
        let param = |way: &str, t: &Option<String>, name: &str| {
            let t = t.as_deref().filter(|t| !self.empty(t))?;
            Some(format!("{way} {} {name}", qualified(t)))
        };
        // Not `request`: the generated C++ client has a variable of that name.
        let params: Vec<String> = [
            param("in", &m.input, "req"),
            param("out", &m.output, "resp"),
        ]
        .into_iter()
        .flatten()
        .collect();
        doc(b, &m.doc);
        b.line(&format!("@id({})", m.ordinal.saturating_add(1)));
        b.line(&format!("{name}({}) -> int32;", params.join(", ")));
        Ok(())
    }
}

/// The group of a service: its package and its name in snake case.
fn group(s: &Service) -> String {
    let mut parts: Vec<String> = s.package.split('.').map(str::to_string).collect();
    parts.push(snake_case(&s.name));
    parts.retain(|p| !p.is_empty());
    parts.join("_")
}

/// Checks that every service has an id of its own, and every method one that fits.
fn check_ids(sent: &[Sent<'_>]) -> Result<(), String> {
    const FIX: &str = "set option (buffers.v1.service).erpc_id to a number from 1 to 255 that no other service on the link has, or leave the service out of eRPC with (buffers.v1.service).targets";
    let (mut ids, mut groups) = (BTreeMap::new(), BTreeMap::new());
    for Sent {
        service: s,
        methods,
    } in sent
    {
        if s.erpc_id == 0 {
            return Err(format!("erpc: {} has no erpc_id; {FIX}", s.node));
        }
        if !(1..=MAX_ID).contains(&s.erpc_id) {
            return Err(format!("erpc: {} has erpc_id {}; {FIX}", s.node, s.erpc_id));
        }
        if let Some(first) = ids.insert(s.erpc_id, &s.node) {
            return Err(format!(
                "erpc: {first} and {} both have erpc_id {}; {FIX}",
                s.node, s.erpc_id
            ));
        }
        if let Some(first) = groups.insert(group(s), &s.node) {
            return Err(format!(
                "erpc: {first} and {} would be generated into the same files, {}; rename one",
                s.node,
                group(s)
            ));
        }
        if let Some(m) = methods
            .iter()
            .find(|m| m.ordinal >= MAX_ID || m.ordinal < 0)
        {
            return Err(format!(
                "erpc: {} is in slot {} of buffers.lock, and eRPC has room for slots 0 to 254; split the service",
                m.node, m.ordinal
            ));
        }
    }
    Ok(())
}
