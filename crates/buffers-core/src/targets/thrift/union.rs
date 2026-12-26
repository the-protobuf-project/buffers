//! Renders a proto oneof as a Thrift union, which is declared at file scope: the
//! arms leave the parent struct, and the parent keeps one field of the union type.

use super::docs::doc;
use super::fieldid::{check_field_id, fits_field_id};
use super::names::{ident, type_name, union_name};
use super::run::Run;
use super::select::live_arms;
use super::types::notes;
use crate::emit::Buf;
use crate::graph::{File, Message, Oneof};

impl Run<'_> {
    /// Reports an unrepresentable field number; whether the declaration may be emitted.
    pub(super) fn check_id(&mut self, node: &str, kind: &str, number: i32) -> bool {
        check_field_id(&mut self.diags, node, kind, number)
    }

    /// The union type a oneof becomes.
    pub(super) fn union(&mut self, b: &mut Buf, f: &File, m: &Message, one: &Oneof) {
        let arms = live_arms(m, one);
        let note = format!(
            "The arms of {}.{}. Exactly one member is set; the ids are the \
             proto field numbers the arms already had.",
            m.name, one.name
        );
        doc(b, &one.doc, &[note]);
        let open = format!("union {} {{", union_type_name(m, one));
        b.block(&open, "}", |b| {
            for arm in arms {
                if !self.check_id(&arm.node, "union arm", arm.number) {
                    continue;
                }
                let (typ, diag) = self.field_type(arm, f);
                self.collect(diag);
                if typ.is_empty() {
                    continue;
                }
                // No modifier: a union member is implicitly optional.
                doc(b, &arm.doc, &notes(arm));
                b.line(&format!("{}: {} {}", arm.number, typ, ident(&arm.name)));
            }
        });
    }

    /// The parent struct's field holding the union, under the lowest arm id that
    /// fits. The silent predicate is used: `union` already reported the others.
    pub(super) fn union_field(&mut self, b: &mut Buf, m: &Message, one: &Oneof) {
        let id = live_arms(m, one)
            .iter()
            .map(|a| a.number)
            .find(|n| fits_field_id(*n))
            .unwrap_or(0);
        if id == 0 {
            return;
        }
        let name = union_type_name(m, one);
        let note = format!(
            "A proto oneof. The arms live in {name}, because Thrift declares a \
             union at file scope rather than inside the struct."
        );
        doc(b, &one.doc, &[note]);
        b.line(&format!("{id}: optional {name} {}", ident(&one.name)));
    }
}

/// The generated union's type name, derived from the owning message's flattened
/// name so two nested messages with a oneof of one name do not collide.
pub(super) fn union_type_name(m: &Message, one: &Oneof) -> String {
    union_name(&type_name(&m.node, &m.package), &one.name)
}
