//! Lookup indexes over a ledger's records, and Go's slot comparison.

use super::lock::{EnumSlots, MessageSlots, ServiceSlots};
use std::collections::BTreeMap;

/// Node to number to ordinal.
pub(super) type NumberIndex = BTreeMap<String, BTreeMap<i32, i32>>;
/// Node to method name to ordinal.
pub(super) type NameIndex = BTreeMap<String, BTreeMap<String, i32>>;

/// Indexes recorded field ordinals. A repeated node or number: the last wins.
pub(super) fn index_messages(ms: &[MessageSlots]) -> NumberIndex {
    ms.iter()
        .map(|m| {
            (
                m.node.clone(),
                m.fields.iter().map(|f| (f.number, f.ordinal)).collect(),
            )
        })
        .collect()
}

/// Indexes recorded enum value ordinals the same way.
pub(super) fn index_enums(es: &[EnumSlots]) -> NumberIndex {
    es.iter()
        .map(|e| {
            (
                e.node.clone(),
                e.values.iter().map(|v| (v.number, v.ordinal)).collect(),
            )
        })
        .collect()
}

/// Indexes recorded method ordinals by name.
pub(super) fn index_services(ss: &[ServiceSlots]) -> NameIndex {
    ss.iter()
        .map(|s| {
            (
                s.node.clone(),
                s.methods
                    .iter()
                    .map(|m| (m.name.clone(), m.ordinal))
                    .collect(),
            )
        })
        .collect()
}

/// Go's `sameSlots`: equal sizes at both levels, then every value of one side
/// against the other side's value, where a missing key reads as 0.
pub(super) fn same_slots<K: Ord>(
    a: &BTreeMap<String, BTreeMap<K, i32>>,
    b: &BTreeMap<String, BTreeMap<K, i32>>,
) -> bool {
    a.len() == b.len()
        && a.iter().all(|(node, mine)| {
            b.get(node).is_some_and(|theirs| {
                mine.len() == theirs.len()
                    && mine
                        .iter()
                        .all(|(k, ordinal)| theirs.get(k).copied().unwrap_or(0) == *ordinal)
            })
        })
}
