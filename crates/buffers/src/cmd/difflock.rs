//! Describes what moved between two ledgers, in terms a reviewer can act on.
//!
//! It reports slots, not YAML. The distinction that matters most is between a
//! removal that moved other fields and one that did not: both change the ledger,
//! but only the first is a wire break.

use buffers_core::ledger::Lock;
use std::collections::BTreeMap;

/// Lists what changed from `before` to `after`, one line each.
pub fn diff_locks(before: &Lock, after: &Lock) -> Vec<String> {
    let mut out = Vec::new();
    let mut before_fields: BTreeMap<&str, BTreeMap<i32, i32>> = BTreeMap::new();
    for m in &before.messages {
        let slots = m.fields.iter().map(|f| (f.number, f.ordinal)).collect();
        before_fields.insert(&m.node, slots);
    }
    for m in &after.messages {
        let node = &m.node;
        let Some(mut old) = before_fields.remove(node.as_str()) else {
            out.push(format!("+ {node} is new ({} fields)", m.fields.len()));
            continue;
        };
        let (mut added, mut moved) = (Vec::new(), Vec::new());
        for f in &m.fields {
            match old.remove(&f.number) {
                None => added.push(format!(
                    "+ {node}.{} (proto field {}) takes ordinal {}",
                    f.name, f.number, f.ordinal
                )),
                Some(was) if was != f.ordinal => moved.push(format!(
                    "! {node}.{} MOVED from ordinal {was} to {}",
                    f.name, f.ordinal
                )),
                Some(_) => {}
            }
        }
        let gone: Vec<String> = old
            .iter()
            .map(|(number, ordinal)| {
                format!("- {node}: proto field {number} (ordinal {ordinal}) is gone")
            })
            .collect();
        let (any_moved, any_gone) = (!moved.is_empty(), !gone.is_empty());
        out.extend(gone);
        out.extend(added);
        out.extend(moved);
        if any_moved {
            out.push(format!(
                "  ^ {node}: this is a WIRE BREAK. Every consumer compiled against the old schema now reads the wrong field. Add a `reserved` declaration for the removed number(s) and regenerate."
            ));
        } else if any_gone {
            out.push(format!(
                "  ^ {node}: no other field moved, so the slot is held and existing consumers are unaffected. Regenerate and commit."
            ));
        }
    }
    out.extend(before_fields.keys().map(|node| format!("- {node} is gone")));
    out
}
