//! Enum value ordinals, and `reserved` syntax for the hints.
//!
//! Port of `ordinal_enum.go`.

use super::types::{Assignment, OrdinalSource, SlotInput};
use crate::diag::{Diagnostic, Rule};
use std::collections::{BTreeMap, HashMap};

/// Resolves an enum's values to the contiguous 0-based positions Cap'n Proto
/// requires: the position among the distinct sorted numbers. An alias shares
/// the ordinal of the first declaration of its number.
pub fn assign_enum_ordinals(
    values: &[SlotInput],
    locked: &BTreeMap<i32, i32>,
    report: &mut dyn FnMut(Diagnostic),
) -> Vec<Assignment> {
    let mut sorted: Vec<&SlotInput> = values.iter().collect();
    // Go's SliceStable here: equal numbers keep their declaration order.
    sorted.sort_by_key(|v| v.number);
    let mut derived: HashMap<i32, i32> = HashMap::new();
    let mut next = 0;
    for v in sorted {
        derived.entry(v.number).or_insert_with(|| {
            next += 1;
            next - 1
        });
    }
    let mut out = Vec::with_capacity(values.len());
    for v in values {
        let mut ordinal = derived.get(&v.number).copied().unwrap_or(0);
        let mut source = OrdinalSource::Derived;
        if let Some(&got) = locked.get(&v.number) {
            if got != ordinal {
                report(Diagnostic {
                    rule: Rule::Ordinal,
                    node: v.node.clone(),
                    message: format!(
                        "buffers.lock records ordinal {got} for enum value {}, but this build derives {ordinal}; the ledger wins",
                        v.number
                    ),
                    hint: "an enum value was probably removed; Cap'n Proto enumerants are positional, so removing one moves every later value".into(),
                });
            }
            ordinal = got;
            source = OrdinalSource::Locked;
        }
        if v.has_pin {
            ordinal = v.pin;
            source = OrdinalSource::Pinned;
        }
        out.push(Assignment {
            node: v.node.clone(),
            ordinal,
            source,
        });
    }
    out
}

/// Renders field numbers as a `reserved` body, collapsing runs into ranges:
/// `3`, `3, 4`, `3 to 5, 9`.
pub fn join_numbers(ns: &[i32]) -> String {
    let Some((&first, rest)) = ns.split_first() else {
        return String::new();
    };
    let mut out = String::new();
    let flush = |out: &mut String, start: i32, prev: i32| {
        if !out.is_empty() {
            out.push_str(", ");
        }
        if start == prev {
            out.push_str(&start.to_string());
        } else if prev == start.wrapping_add(1) {
            out.push_str(&format!("{start}, {prev}"));
        } else {
            out.push_str(&format!("{start} to {prev}"));
        }
    };
    let (mut start, mut prev) = (first, first);
    for &n in rest {
        if n == prev.wrapping_add(1) {
            prev = n;
            continue;
        }
        flush(&mut out, start, prev);
        start = n;
        prev = n;
    }
    flush(&mut out, start, prev);
    out
}
