//! Drives the ordinal pass over a set of messages, enums and services.
//!
//! Port of `assignSlots`, `assignFieldSlots`, `assignValueSlots` and
//! `assignMethodSlots` in `slots.go`, over the ledger's own inputs. The caller
//! drops map entries and imported types before it gets here: their slots belong
//! to the module that emits them.

use super::assign::assign_field_ordinals;
use super::enums::assign_enum_ordinals;
use super::lock::{Lock, MethodEntry, SlotEntry};
use super::methods::assign_method_ordinals;
use super::record::Recorder;
use super::types::{Assignment, EnumInput, MessageInput, ServiceInput, Slot, SlotInput};
use crate::diag::Diagnostic;

/// One message's resolved slots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageResult {
    /// The message's full name.
    pub full_name: String,
    /// The slot of each field, in input order.
    pub assignments: Vec<Assignment>,
    /// The reserved slots that carry no live field.
    pub reserved: Vec<Slot>,
}

/// One enum's or service's resolved slots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListResult {
    /// The full name.
    pub full_name: String,
    /// The slot of each value or method, in input order.
    pub assignments: Vec<Assignment>,
}

/// What the pass resolved, and the ledger it recorded.
#[derive(Debug)]
pub struct Assigned {
    /// Messages, sorted by full name.
    pub messages: Vec<MessageResult>,
    /// Enums, sorted by full name.
    pub enums: Vec<ListResult>,
    /// Services, sorted by full name.
    pub services: Vec<ListResult>,
    /// The new ledger.
    pub lock: Lock,
}

/// Entries of the ledger, one per assignment, named after their inputs.
fn entries(inputs: &[SlotInput], assigned: &[Assignment]) -> Vec<SlotEntry> {
    inputs
        .iter()
        .zip(assigned)
        .map(|(i, a)| SlotEntry {
            number: i.number,
            ordinal: a.ordinal,
            name: i.name.clone(),
        })
        .collect()
}

/// Runs the pass. Nodes are visited in name order, so the diagnostics and the
/// ledger do not depend on the order of the inputs. `field_pin` is the
/// vocabulary's spelling of the field ordinal option, or empty.
///
/// The caller must leave out map-entry messages and every message or enum of a
/// file that is not generated (Go's `slots.go` skips both): a map entry's two
/// slots belong to whichever target synthesizes it, and an imported type's
/// slots belong to the module that emits it. This function records and reports
/// on everything it is given, so passing them would put another module's
/// numbering into this ledger and report on holes this run has no standing to
/// comment on.
pub fn assign_slots(
    old: &Lock,
    messages: &[MessageInput],
    enums: &[EnumInput],
    services: &[ServiceInput],
    field_pin: &str,
    report: &mut dyn FnMut(Diagnostic),
) -> Assigned {
    let mut rec = Recorder::new();
    let mut msgs: Vec<&MessageInput> = messages.iter().collect();
    msgs.sort_by(|a, b| a.full_name.cmp(&b.full_name));
    let mut out = Assigned {
        messages: Vec::new(),
        enums: Vec::new(),
        services: Vec::new(),
        lock: Lock::new(),
    };
    for m in msgs {
        let (assignments, reserved) = assign_field_ordinals(
            &m.full_name,
            &m.fields,
            &m.reserved,
            old.field_slots(&m.full_name),
            report,
            field_pin,
        );
        rec.message(&m.full_name, entries(&m.fields, &assignments));
        out.messages.push(MessageResult {
            full_name: m.full_name.clone(),
            assignments,
            reserved,
        });
    }
    let mut es: Vec<&EnumInput> = enums.iter().collect();
    es.sort_by(|a, b| a.full_name.cmp(&b.full_name));
    for e in es {
        let assignments = assign_enum_ordinals(&e.values, old.value_slots(&e.full_name), report);
        rec.enum_values(&e.full_name, entries(&e.values, &assignments));
        out.enums.push(ListResult {
            full_name: e.full_name.clone(),
            assignments,
        });
    }
    let mut ss: Vec<&ServiceInput> = services.iter().collect();
    ss.sort_by(|a, b| a.full_name.cmp(&b.full_name));
    for s in ss {
        let assignments =
            assign_method_ordinals(&s.methods, old.method_slots(&s.full_name), report);
        let methods = s
            .methods
            .iter()
            .zip(&assignments)
            .map(|(m, a)| MethodEntry {
                name: m.name.clone(),
                ordinal: a.ordinal,
            })
            .collect();
        rec.service(&s.full_name, methods);
        out.services.push(ListResult {
            full_name: s.full_name.clone(),
            assignments,
        });
    }
    out.lock = rec.into_lock();
    out
}
