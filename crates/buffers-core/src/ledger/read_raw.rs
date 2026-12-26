//! The ledger as it sits in the file, before it becomes a `Lock`.

use super::lock::{EnumSlots, Lock, MessageSlots, MethodEntry, ServiceSlots, SlotEntry};
use super::read_num::{int, int32};
use serde::Deserialize;

/// A recorded slot as it sits in the file.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct RawSlot {
    /// The field number or enum value.
    #[serde(deserialize_with = "int32")]
    number: i32,
    /// The slot.
    #[serde(deserialize_with = "int32")]
    ordinal: i32,
    /// Commentary.
    name: Option<String>,
}

/// A recorded method as it sits in the file.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct RawMethod {
    /// The method name.
    name: Option<String>,
    /// The slot.
    #[serde(deserialize_with = "int32")]
    ordinal: i32,
}

/// A message record.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct RawMessage {
    /// The full name.
    message: Option<String>,
    /// The field slots.
    fields: Option<Vec<RawSlot>>,
}

/// An enum record.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct RawEnum {
    /// The full name.
    r#enum: Option<String>,
    /// The value slots.
    values: Option<Vec<RawSlot>>,
}

/// A service record.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct RawService {
    /// The full name.
    service: Option<String>,
    /// The method slots.
    methods: Option<Vec<RawMethod>>,
}

/// The whole file.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
pub(super) struct RawLock {
    /// The schema version; absent reads as 0.
    #[serde(deserialize_with = "int")]
    pub(super) version: i64,
    /// Message records.
    messages: Option<Vec<RawMessage>>,
    /// Enum records.
    enums: Option<Vec<RawEnum>>,
    /// Service records.
    services: Option<Vec<RawService>>,
}

/// Turns raw slots into entries.
fn slots(raw: Option<Vec<RawSlot>>) -> Vec<SlotEntry> {
    raw.unwrap_or_default()
        .into_iter()
        .map(|s| SlotEntry {
            number: s.number,
            ordinal: s.ordinal,
            name: s.name.unwrap_or_default(),
        })
        .collect()
}

impl From<RawLock> for Lock {
    fn from(r: RawLock) -> Lock {
        let messages = r
            .messages
            .unwrap_or_default()
            .into_iter()
            .map(|m| MessageSlots {
                node: m.message.unwrap_or_default(),
                fields: slots(m.fields),
            });
        let enums = r.enums.unwrap_or_default().into_iter().map(|e| EnumSlots {
            node: e.r#enum.unwrap_or_default(),
            values: slots(e.values),
        });
        let services = r
            .services
            .unwrap_or_default()
            .into_iter()
            .map(|s| ServiceSlots {
                node: s.service.unwrap_or_default(),
                methods: s
                    .methods
                    .unwrap_or_default()
                    .into_iter()
                    .map(|m| MethodEntry {
                        name: m.name.unwrap_or_default(),
                        ordinal: m.ordinal,
                    })
                    .collect(),
            });
        Lock::from_parts(
            r.version,
            messages.collect(),
            enums.collect(),
            services.collect(),
        )
    }
}
