//! The types the methods use, each after the ones it holds, because eRPC knows a type
//! only below its declaration.

use super::services::Sent;
use super::{Run, allows};
use crate::graph::{Field, Kind, Message};
use std::collections::BTreeSet;

/// The walk's state.
#[derive(Default)]
struct Walk {
    /// The types met, by full name.
    met: BTreeSet<String>,
    /// The messages the walk is inside of, outermost first.
    open: Vec<String>,
    /// The types in the order to declare them.
    order: Vec<String>,
}

/// The field that holds the type: the value for a map.
pub(super) fn holder(f: &Field) -> &Field {
    f.map_value.as_deref().unwrap_or(f)
}

impl<'a> Run<'a> {
    /// The full names of the messages and enums of the methods, in the order to
    /// declare them. A message that holds itself is an error.
    pub(super) fn reached(&self, sent: &[Sent<'_>]) -> Result<Vec<String>, String> {
        let mut walk = Walk::default();
        for m in sent.iter().flat_map(|s| &s.methods) {
            for t in [&m.input, &m.output].into_iter().flatten() {
                self.visit(t, &m.node, &mut walk)?;
            }
        }
        Ok(walk.order)
    }

    /// Visits a message used by the method named.
    fn visit(&self, name: &str, method: &str, walk: &mut Walk) -> Result<(), String> {
        if let Some(at) = walk.open.iter().position(|o| o == name) {
            let mut path = walk.open[at..].to_vec();
            path.push(name.to_string());
            return Err(format!(
                "erpc: {method} uses a message that holds itself ({}), and an eRPC struct cannot; leave out a field of it or the method, with skip or targets in its buffers.v1 option",
                path.join(" > ")
            ));
        }
        let Some(m) = self.schema.message(name) else {
            return Ok(());
        };
        if walk.met.contains(name) {
            return Ok(());
        }
        walk.open.push(name.to_string());
        for f in self.live(m) {
            let held = holder(f);
            match held.kind {
                Kind::Message => self.visit(&held.message, method, walk)?,
                Kind::Enum if walk.met.insert(held.enum_name.clone()) => {
                    walk.order.push(held.enum_name.clone());
                }
                _ => {}
            }
        }
        walk.open.pop();
        walk.met.insert(name.to_string());
        walk.order.push(name.to_string());
        Ok(())
    }

    /// Whether eRPC gets the message.
    pub(super) fn message_visible(&self, name: &str) -> bool {
        self.schema
            .message(name)
            .is_some_and(|m| !m.skip && allows(&m.targets))
    }

    /// Whether the type of a field, if it has one of its own, is there.
    pub(super) fn type_visible(&self, f: &Field) -> bool {
        let f = holder(f);
        match f.kind {
            Kind::Message => self.message_visible(&f.message),
            Kind::Enum => self
                .schema
                .enum_(&f.enum_name)
                .is_some_and(|e| !e.skip && e.values.iter().any(|v| !v.skip)),
            _ => true,
        }
    }

    /// Whether the proto lets the field into eRPC: it, and the oneof it is in.
    pub(super) fn wanted(&self, m: &Message, f: &Field) -> bool {
        let oneof = f.oneof.as_deref();
        let skipped = m
            .oneofs
            .iter()
            .any(|o| o.skip && Some(o.node.as_str()) == oneof);
        !f.skip && allows(&f.targets) && !skipped
    }

    /// The fields that become members, in the order they are sent.
    pub(super) fn live<'m>(&self, m: &'m Message) -> Vec<&'m Field> {
        let live = |f: &&Field| self.wanted(m, f) && self.type_visible(f);
        m.fields.iter().filter(live).collect()
    }

    /// Whether the message has no member. eRPC has no empty struct, so such a message
    /// is not declared, and no field or parameter of it is written. Only called when
    /// `reached` found that no message holds itself.
    pub(super) fn empty(&self, name: &str) -> bool {
        self.schema
            .message(name)
            .is_none_or(|m| self.live(m).into_iter().all(|f| self.carries_nothing(f)))
    }

    /// Whether a field is no member: its message is empty and it has no presence that
    /// says more, as an arm of a oneof and an `optional` have.
    pub(super) fn carries_nothing(&self, f: &Field) -> bool {
        let held = holder(f);
        held.kind == Kind::Message
            && f.kind != Kind::Map
            && self.empty(&held.message)
            && f.oneof.is_none()
            && !f.optional
    }
}
