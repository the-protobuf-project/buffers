//! The recorder: a build's assignments accumulated into a fresh ledger.
//!
//! Port of `Recorder` in `lock_record.go`. It is separate from the ledger being
//! read, so the two never alias.

use super::gosort::sort_slice;
use super::lock::{EnumSlots, Lock, MessageSlots, MethodEntry, ServiceSlots, SlotEntry};

/// Accumulates a build's assignments into a fresh ledger.
#[derive(Debug, Default)]
pub struct Recorder {
    /// The ledger being accumulated.
    out: Lock,
}

impl Recorder {
    /// Starts an empty ledger to record into.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records one message's assignments. An empty list records nothing. The
    /// entries are sorted by number with Go's unstable `sort.Slice`.
    pub fn message(&mut self, node: &str, mut fields: Vec<SlotEntry>) {
        if fields.is_empty() {
            return;
        }
        sort_slice(&mut fields, |a, b| a.number < b.number);
        self.out.messages.push(MessageSlots {
            node: node.to_string(),
            fields,
        });
    }

    /// Records one enum's assignments. With `allow_alias` two values share a
    /// number; their order then comes from Go's unstable sort, reproduced here.
    pub fn enum_values(&mut self, node: &str, mut values: Vec<SlotEntry>) {
        if values.is_empty() {
            return;
        }
        sort_slice(&mut values, |a, b| a.number < b.number);
        self.out.enums.push(EnumSlots {
            node: node.to_string(),
            values,
        });
    }

    /// Records one service's assignments. Methods keep declaration order.
    pub fn service(&mut self, node: &str, methods: Vec<MethodEntry>) {
        if methods.is_empty() {
            return;
        }
        self.out.services.push(ServiceSlots {
            node: node.to_string(),
            methods,
        });
    }

    /// The recorded ledger with its sections sorted by node name.
    pub fn into_lock(mut self) -> Lock {
        sort_slice(&mut self.out.messages, |a, b| a.node < b.node);
        sort_slice(&mut self.out.enums, |a, b| a.node < b.node);
        sort_slice(&mut self.out.services, |a, b| a.node < b.node);
        self.out.reindex();
        self.out
    }
}
