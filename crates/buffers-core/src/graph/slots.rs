//! Drives the ordinal pass over the built graph and records the result in the
//! ledger: the half of the ordinal code that walks the graph and feeds it.

use super::builder::Builder;
use super::{File, Message};
use crate::ledger::{
    EnumInput, Lock, MessageInput, MethodInput, ServiceInput, SlotInput, assign_slots,
};

/// The ordinal inputs of the fields of a message, which are already in field
/// number order. A field's ordinal still holds its pin.
fn field_inputs(msg: &Message) -> Vec<SlotInput> {
    msg.fields
        .iter()
        .map(|f| {
            let i = SlotInput::new(&f.node, &f.name, f.number).pinned(f.ordinal);
            if f.skip { i.skipped() } else { i }
        })
        .collect()
}

impl Builder<'_> {
    /// Runs the ordinal pass over every indexed message and enum.
    ///
    /// It walks the index, not the file tree, so nested messages and imported
    /// types take the same path as top-level generated ones. A map entry is
    /// never emitted as itself, and an imported type's slots belong to the module
    /// that emits it: taking a position on them would put another module's
    /// numbering into this ledger.
    pub(super) fn assign_slots(&mut self) -> Lock {
        let messages: Vec<MessageInput> = self
            .messages
            .values()
            .filter(|m| !m.is_map_entry && self.is_generated(&m.file))
            .map(|m| MessageInput {
                full_name: m.node.clone(),
                fields: field_inputs(m),
                reserved: m.reserved_ranges.clone(),
            })
            .collect();
        let enums: Vec<EnumInput> = self
            .enums
            .values()
            .filter(|e| self.is_generated(&e.file))
            .map(|e| EnumInput {
                full_name: e.node.clone(),
                values: e
                    .values
                    .iter()
                    .map(|v| {
                        let i = SlotInput::new(&v.node, &v.name, v.number).pinned(v.ordinal);
                        if v.skip { i.skipped() } else { i }
                    })
                    .collect(),
            })
            .collect();
        let mut pending = Vec::new();
        let done = assign_slots(
            &self.lock,
            &messages,
            &enums,
            &[],
            &self.vocab.field_ordinal,
            &mut |d| pending.push(d),
        );
        self.pending.extend(pending);
        for r in done.messages {
            let Some(msg) = self.messages.get_mut(&r.full_name) else {
                continue;
            };
            for (f, a) in msg.fields.iter_mut().zip(&r.assignments) {
                f.ordinal = a.ordinal;
                f.ordinal_source = a.source;
            }
            msg.reserved = r.reserved;
        }
        for r in done.enums {
            let Some(e) = self.enums.get_mut(&r.full_name) else {
                continue;
            };
            for (v, a) in e.values.iter_mut().zip(&r.assignments) {
                v.ordinal = a.ordinal;
                v.ordinal_source = a.source;
            }
        }
        done.lock
    }

    /// Numbers the methods of the services of the generated files, in
    /// declaration order, not name order: a Cap'n Proto interface's ordinals
    /// are positional, and ordering by name would move every method the first
    /// time somebody added an `AbortJob`. The ledger is what catches a method
    /// inserted in the middle.
    pub(super) fn assign_method_slots(&mut self, files: &mut [File]) -> Lock {
        let services: Vec<ServiceInput> = files
            .iter()
            .flat_map(|f| &f.services)
            .map(|s| ServiceInput {
                full_name: s.node.clone(),
                methods: s
                    .methods
                    .iter()
                    .map(|m| MethodInput::new(&m.node, &m.name).pinned(m.ordinal))
                    .collect(),
            })
            .collect();
        let mut pending = Vec::new();
        let done = assign_slots(
            &self.lock,
            &[],
            &[],
            &services,
            &self.vocab.field_ordinal,
            &mut |d| pending.push(d),
        );
        self.pending.extend(pending);
        for r in done.services {
            let svc = files
                .iter_mut()
                .flat_map(|f| &mut f.services)
                .find(|s| s.node == r.full_name);
            let Some(svc) = svc else { continue };
            for (m, a) in svc.methods.iter_mut().zip(&r.assignments) {
                m.ordinal = a.ordinal;
                m.ordinal_source = a.source;
            }
        }
        done.lock
    }
}
