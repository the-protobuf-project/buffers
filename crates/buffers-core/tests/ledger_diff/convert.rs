//! Conversions from the case and result files to the ledger's own types.

use super::model::{JAsg, JDiag, JOld, JOldE, JSlot};
use buffers_core::diag::Diagnostic;
use buffers_core::ledger::{
    Assignment, EnumSlots, Lock, MessageSlots, MethodEntry, ServiceSlots, SlotEntry, SlotInput,
};

/// Converts slots.
pub fn slots(v: &[JSlot]) -> Vec<SlotInput> {
    let conv = |s: &JSlot| {
        let slot = SlotInput::new(&s.node, &s.name, s.number);
        if s.has_pin { slot.pinned(s.pin) } else { slot }
    };
    v.iter().map(conv).collect()
}

/// Entries of an old ledger.
pub fn old_entries(v: &[JOldE]) -> Vec<SlotEntry> {
    v.iter()
        .map(|e| SlotEntry {
            number: e.number,
            ordinal: e.ordinal,
            name: e.name.clone(),
        })
        .collect()
}

/// Converts the old ledger of a case.
pub fn old_lock(o: &JOld) -> Lock {
    let messages = o.messages.iter().map(|(n, e)| MessageSlots {
        node: n.clone(),
        fields: old_entries(e),
    });
    let enums = o.enums.iter().map(|(n, e)| EnumSlots {
        node: n.clone(),
        values: old_entries(e),
    });
    let services = o.services.iter().map(|(n, ms)| ServiceSlots {
        node: n.clone(),
        methods: ms
            .iter()
            .map(|m| MethodEntry {
                name: m.name.clone(),
                ordinal: m.ordinal,
            })
            .collect(),
    });
    Lock::from_parts(1, messages.collect(), enums.collect(), services.collect())
}

/// Converts diagnostics to the result file's shape.
pub fn jd(ds: &[Diagnostic]) -> Vec<JDiag> {
    let conv = |d: &Diagnostic| JDiag {
        rule: d.rule.name().to_string(),
        node: d.node.clone(),
        message: d.message.clone(),
        hint: d.hint.clone(),
    };
    ds.iter().map(conv).collect()
}

/// Converts assignments to the result file's shape.
pub fn ja(v: &[Assignment]) -> Vec<JAsg> {
    v.iter()
        .map(|a| JAsg {
            node: a.node.clone(),
            ordinal: a.ordinal,
            source: a.source.name().into(),
        })
        .collect()
}
