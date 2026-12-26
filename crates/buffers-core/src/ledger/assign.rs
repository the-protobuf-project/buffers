//! Precedence: derivation, then the ledger, then a pin.
//!
//! Port of `ordinal_assign.go`. A disagreement between the three becomes a
//! diagnostic, never a silent choice.

use super::derive::{MAX_ORDINAL_SPACE, derive_ordinals};
use super::enums::join_numbers;
use super::gosort::sort_slice;
use super::types::{Assignment, OrdinalSource, ReservedRange, Slot, SlotInput};
use crate::diag::{Diagnostic, Rule};
use std::collections::{BTreeMap, HashMap};

/// Builds an ordinal diagnostic.
fn ordinal_diag(node: &str, message: String, hint: String) -> Diagnostic {
    Diagnostic {
        rule: Rule::Ordinal,
        node: node.to_string(),
        message,
        hint,
    }
}

/// The text, or the fallback when it is empty (Go's orDefault).
pub fn or_default<'a>(got: &'a str, fallback: &'a str) -> &'a str {
    if got.is_empty() { fallback } else { got }
}

/// Resolves every field of one message to a final slot, and reports what it had
/// to reconcile. Returns the assignments in input order and the reserved slots
/// that carry no live field. `pin` is the vocabulary's spelling of the ordinal
/// option, or empty.
pub fn assign_field_ordinals(
    owner: &str,
    fields: &[SlotInput],
    reserved: &[ReservedRange],
    locked: &BTreeMap<i32, i32>,
    report: &mut dyn FnMut(Diagnostic),
    pin: &str,
) -> (Vec<Assignment>, Vec<Slot>) {
    let numbers: Vec<i32> = fields.iter().map(|f| f.number).collect();
    let derived = derive_ordinals(&numbers, reserved);
    if derived.truncated {
        report(ordinal_diag(
            owner,
            format!(
                "reserved ranges would occupy more than {MAX_ORDINAL_SPACE} ordinals, so they were not expanded; ordinals are derived from the live fields alone and cannot reconstruct a deleted field's slot"
            ),
            "narrow the reserved ranges to the numbers actually used, or rely on buffers.lock to hold the slots".into(),
        ));
    }
    report_unreserved_gaps(owner, &numbers, &derived.ordinals, report);

    let mut out = Vec::with_capacity(fields.len());
    let mut by_ordinal: HashMap<i32, String> = HashMap::new();
    for f in fields {
        // A number the derivation never saw cannot occur: every field's number is in it.
        let mut ordinal = derived.ordinals.get(&f.number).copied().unwrap_or(0);
        let mut source = OrdinalSource::Derived;
        if let Some(&got) = locked.get(&f.number) {
            if got != ordinal {
                report(ordinal_diag(
                    &f.node,
                    format!(
                        "buffers.lock records ordinal {got} for field number {}, but this build derives {ordinal}; the ledger wins, because a consumer compiled against {got} is still reading it",
                        f.number
                    ),
                    "a field was probably removed without a `reserved` declaration — add it, and the two will agree again".into(),
                ));
            }
            ordinal = got;
            source = OrdinalSource::Locked;
        }
        if f.has_pin {
            if source == OrdinalSource::Locked && f.pin != ordinal {
                report(ordinal_diag(
                    &f.node,
                    format!(
                        "{} pins {}, but buffers.lock records {ordinal}; the pin wins and the ledger will be rewritten",
                        or_default(pin, "an explicit ordinal"),
                        f.pin
                    ),
                    format!(
                        "if the pin is correct this is a one-time adoption; if it is not, every consumer reading slot {ordinal} will start reading the wrong field"
                    ),
                ));
            }
            ordinal = f.pin;
            source = OrdinalSource::Pinned;
        }
        if ordinal < 0 {
            report(ordinal_diag(
                &f.node,
                format!("ordinal {ordinal} is negative; target ordinals are 0-based"),
                "proto field numbers start at 1 and ordinals at 0 — a pin is not a field number"
                    .into(),
            ));
            ordinal = 0;
        }
        if let Some(other) = by_ordinal.get(&ordinal) {
            report(ordinal_diag(
                &f.node,
                format!("ordinal {ordinal} is already taken by {other}"),
                format!(
                    "two fields on one slot cannot both be read; remove one of the {} pins",
                    or_default(pin, "ordinal")
                ),
            ));
        }
        by_ordinal.insert(ordinal, f.node.clone());
        out.push(Assignment {
            node: f.node.clone(),
            ordinal,
            source,
        });
    }

    let mut slots = Vec::with_capacity(derived.held.len());
    for &number in &derived.held {
        let ordinal = derived.ordinals.get(&number).copied().unwrap_or(0);
        if let Some(other) = by_ordinal.get(&ordinal) {
            report(ordinal_diag(
                other,
                format!("ordinal {ordinal} is pinned onto the slot reserved field number {number} was holding open"),
                "a consumer compiled before that field was removed still reads this slot; pin to a free ordinal, or drop the `reserved` declaration if the slot is genuinely reusable".into(),
            ));
            continue;
        }
        slots.push(Slot { ordinal, number });
    }
    (out, slots)
}

/// Flags a hole in the field numbers that no `reserved` declaration accounts for.
/// At most 16 numbers are listed.
pub fn report_unreserved_gaps(
    owner: &str,
    numbers: &[i32],
    derived: &BTreeMap<i32, i32>,
    report: &mut dyn FnMut(Diagnostic),
) {
    if numbers.len() < 2 {
        return;
    }
    let mut sorted = numbers.to_vec();
    sort_slice(&mut sorted, |a, b| a < b);
    let mut gaps: Vec<i32> = Vec::new();
    'outer: for w in sorted.windows(2) {
        let (prev, cur) = (w[0], w[1]);
        let mut n = prev.wrapping_add(1);
        while n < cur {
            if !derived.contains_key(&n) {
                gaps.push(n);
                if gaps.len() >= 16 {
                    break 'outer;
                }
            }
            n += 1;
        }
    }
    if gaps.is_empty() {
        return;
    }
    let list = join_numbers(&gaps);
    report(ordinal_diag(
        owner,
        format!(
            "field numbers {list} are unused and not reserved, so ordinals are assigned as if they never existed"
        ),
        format!(
            "if a field was removed there, add `reserved {list};` — without it every field after the hole has shifted down one slot and existing consumers now read the wrong one"
        ),
    ));
}
