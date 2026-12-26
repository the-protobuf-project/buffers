//! Method ordinals: declaration order, the ledger, then a pin.
//!
//! Port of `assignMethodSlots` in `slots.go`.

use super::types::{Assignment, MethodInput, OrdinalSource};
use crate::diag::{Diagnostic, Rule};
use std::collections::BTreeMap;

/// Numbers an interface's methods. Declaration order, not name order: Cap'n
/// Proto method ordinals are positional. `locked` is the ledger's ordinal by
/// method name. A pin of 0 means none, as in Go.
pub fn assign_method_ordinals(
    methods: &[MethodInput],
    locked: &BTreeMap<String, i32>,
    report: &mut dyn FnMut(Diagnostic),
) -> Vec<Assignment> {
    let mut out = Vec::with_capacity(methods.len());
    for (i, m) in methods.iter().enumerate() {
        let mut ordinal = i as i32;
        let mut source = OrdinalSource::Derived;
        if let Some(&got) = locked.get(&m.name) {
            if got != ordinal {
                report(Diagnostic {
                    rule: Rule::Ordinal,
                    node: m.node.clone(),
                    message: format!(
                        "buffers.lock records method ordinal {got}, but this build derives {ordinal}; the ledger wins"
                    ),
                    hint: "a method was inserted or removed above this one; Cap'n Proto method ordinals are positional".into(),
                });
            }
            ordinal = got;
            source = OrdinalSource::Locked;
        }
        if m.pin != 0 {
            ordinal = m.pin;
            source = OrdinalSource::Pinned;
        }
        out.push(Assignment {
            node: m.node.clone(),
            ordinal,
            source,
        });
    }
    out
}
