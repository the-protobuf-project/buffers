//! The ledger: what `buffers.lock` records, its lookups and its equality.
//!
//! Port of `lock.go` and the `Equal` part of `lock_record.go`.

use super::lock_index::{
    NameIndex, NumberIndex, index_enums, index_messages, index_services, same_slots,
};
use std::collections::BTreeMap;

/// The ledger's schema version; a different one is refused.
pub const LOCK_VERSION: i64 = 1;

/// The ledger's conventional file name.
pub const LOCK_FILE_NAME: &str = "buffers.lock";

/// One recorded field or enum value. `name` is commentary and never read back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SlotEntry {
    /// The proto field number or enum value: the key.
    pub number: i32,
    /// The target slot assigned to it.
    pub ordinal: i32,
    /// The proto name, for a human reading a diff.
    pub name: String,
}

/// One recorded method, keyed by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MethodEntry {
    /// The method's own name.
    pub name: String,
    /// The method's position in the interface.
    pub ordinal: i32,
}

/// One message's recorded field ordinals.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageSlots {
    /// The message's full proto name.
    pub node: String,
    /// Its slots, ordered by field number.
    pub fields: Vec<SlotEntry>,
}

/// One enum's recorded value ordinals.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnumSlots {
    /// The enum's full proto name.
    pub node: String,
    /// Its slots, ordered by value.
    pub values: Vec<SlotEntry>,
}

/// One service's recorded method ordinals.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServiceSlots {
    /// The service's full proto name.
    pub node: String,
    /// Its slots, in declaration order.
    pub methods: Vec<MethodEntry>,
}

/// The ordinal ledger. The record slices are the ledger; the indexes are a
/// cache rebuilt by `reindex`, as in Go.
#[derive(Clone, Debug)]
pub struct Lock {
    /// The schema version.
    pub version: i64,
    /// Each message's recorded field ordinals.
    pub messages: Vec<MessageSlots>,
    /// Each enum's recorded value ordinals.
    pub enums: Vec<EnumSlots>,
    /// Each service's recorded method ordinals.
    pub services: Vec<ServiceSlots>,
    /// Lookup cache for messages.
    msg_idx: NumberIndex,
    /// Lookup cache for enums.
    enum_idx: NumberIndex,
    /// Lookup cache for services.
    svc_idx: NameIndex,
}

impl Lock {
    /// An empty ledger, which is what a first run starts from.
    pub fn new() -> Self {
        Self::from_parts(LOCK_VERSION, Vec::new(), Vec::new(), Vec::new())
    }

    /// A ledger from its records, indexed.
    pub fn from_parts(
        version: i64,
        messages: Vec<MessageSlots>,
        enums: Vec<EnumSlots>,
        services: Vec<ServiceSlots>,
    ) -> Self {
        let mut l = Self {
            version,
            messages,
            enums,
            services,
            msg_idx: BTreeMap::new(),
            enum_idx: BTreeMap::new(),
            svc_idx: BTreeMap::new(),
        };
        l.reindex();
        l
    }

    /// Rebuilds the lookup caches from the records.
    pub fn reindex(&mut self) {
        self.msg_idx = index_messages(&self.messages);
        self.enum_idx = index_enums(&self.enums);
        self.svc_idx = index_services(&self.services);
    }

    /// The recorded field ordinals of a message; empty when the ledger has not seen it.
    pub fn field_slots(&self, node: &str) -> &BTreeMap<i32, i32> {
        static EMPTY: BTreeMap<i32, i32> = BTreeMap::new();
        self.msg_idx.get(node).unwrap_or(&EMPTY)
    }

    /// The recorded value ordinals of an enum.
    pub fn value_slots(&self, node: &str) -> &BTreeMap<i32, i32> {
        static EMPTY: BTreeMap<i32, i32> = BTreeMap::new();
        self.enum_idx.get(node).unwrap_or(&EMPTY)
    }

    /// The recorded method ordinals of a service.
    pub fn method_slots(&self, node: &str) -> &BTreeMap<String, i32> {
        static EMPTY: BTreeMap<String, i32> = BTreeMap::new();
        self.svc_idx.get(node).unwrap_or(&EMPTY)
    }

    /// Whether two ledgers record the same assignments, ignoring names. It
    /// indexes the records, not the caches, so a ledger built by hand compares
    /// correctly. The version is not compared, as in Go.
    ///
    /// Like Go's `Equal`, it looks a key that the other side lacks up as
    /// ordinal 0: two nodes of the same size whose differing key has ordinal 0
    /// on the side that has it compare equal (`{1: 0}` and `{2: 0}`). That is
    /// Go's behaviour and is kept. Only the receiver's entries are looked up in
    /// `other`, so the result is not symmetric: `{1: 0}` equals `{2: 3}`, but
    /// `{2: 3}` does not equal `{1: 0}`.
    pub fn equal(&self, other: &Lock) -> bool {
        same_slots(
            &index_messages(&self.messages),
            &index_messages(&other.messages),
        ) && same_slots(&index_enums(&self.enums), &index_enums(&other.enums))
            && same_slots(
                &index_services(&self.services),
                &index_services(&other.services),
            )
    }
}

impl Default for Lock {
    fn default() -> Self {
        Self::new()
    }
}
