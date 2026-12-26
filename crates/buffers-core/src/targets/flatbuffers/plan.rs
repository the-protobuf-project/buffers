//! Turns a message's neutral ordinals into FlatBuffers `id:` attributes.
//!
//! A oneof is N fields in proto and one union field here: the arms share one
//! slot. A union field occupies two vtable slots, because flatc synthesizes a
//! hidden `<name>_type` discriminant, and with explicit ids it must take the id
//! just before the value's: the union consumes a pair and the id written in the
//! schema is the second. The plan is a walk in ordinal order, so a field added
//! to the .proto lands in a slot at the end.

use crate::diag::go_quote;
use crate::graph::{Field, Oneof};
use crate::ledger::Slot;
use std::collections::HashSet;

/// One entry in a table's vtable, as this target renders it.
#[derive(Clone, Debug)]
pub enum Planned<'a> {
    /// An ordinary field.
    Field {
        /// The field.
        field: &'a Field,
        /// The `id:` attribute.
        id: i32,
    },
    /// A oneof rendered as a union, consuming two ids.
    Union {
        /// The oneof's first arm.
        first: &'a Field,
        /// The oneof.
        oneof: &'a Oneof,
        /// The `id:` attribute: the value's id, the second of the pair.
        id: i32,
    },
    /// A slot held open for a field that no longer exists.
    Placeholder {
        /// The `id:` attribute.
        id: i32,
        /// What is holding the slot, for the comment in the schema.
        why: String,
    },
}

impl Planned<'_> {
    /// The id the entry is written with.
    pub fn id(&self) -> i32 {
        match self {
            Planned::Field { id, .. }
            | Planned::Union { id, .. }
            | Planned::Placeholder { id, .. } => *id,
        }
    }
}

/// What a plan entry came from, in ordinal order.
enum Entry<'a> {
    /// A field of the message.
    Field(&'a Field),
    /// A reserved slot.
    Reserved(&'a Slot),
}

/// Assigns ids across a message's fields and reserved slots, in ordinal order.
///
/// Skipped and reserved entries become deprecated placeholders: `(deprecated)`
/// keeps the vtable slot allocated and drops the accessor. A later arm of a
/// oneof already given its union slot contributes nothing.
pub fn plan_slots<'a>(
    fields: &'a [Field],
    reserved: &'a [Slot],
    oneofs: &'a [Oneof],
) -> Vec<Planned<'a>> {
    let mut entries: Vec<(i32, Entry<'a>)> = fields
        .iter()
        .map(|f| (f.ordinal, Entry::Field(f)))
        .collect();
    entries.extend(reserved.iter().map(|s| (s.ordinal, Entry::Reserved(s))));
    entries.sort_by_key(|(ordinal, _)| *ordinal);

    let (mut out, mut next) = (Vec::new(), 0);
    let mut seen: HashSet<&str> = HashSet::new();
    let hold = |out: &mut Vec<Planned<'a>>, next: &mut i32, why: String| {
        out.push(Planned::Placeholder { id: *next, why });
        *next += 1;
    };
    for (_, e) in entries {
        let f = match e {
            Entry::Reserved(s) => {
                hold(
                    &mut out,
                    &mut next,
                    format!("proto field {} was removed and reserved", s.number),
                );
                continue;
            }
            Entry::Field(f) => f,
        };
        let one = f
            .oneof
            .as_ref()
            .and_then(|n| oneofs.iter().find(|o| &o.node == n));
        if f.skip {
            let why = format!(
                "{} is excluded by (buffers.v1.field).skip, and its slot stays spoken for",
                go_quote(&f.name)
            );
            hold(&mut out, &mut next, why);
            continue;
        }
        let Some(one) = one else {
            out.push(Planned::Field { field: f, id: next });
            next += 1;
            continue;
        };
        if !seen.insert(one.name.as_str()) {
            continue;
        }
        if one.skip {
            hold(
                &mut out,
                &mut next,
                format!(
                    "oneof {} is excluded by (buffers.v1.oneof).skip",
                    go_quote(&one.name)
                ),
            );
            continue;
        }
        // The discriminant takes `next`; the value takes `next + 1` and is
        // what the schema names.
        out.push(Planned::Union {
            first: f,
            oneof: one,
            id: next + 1,
        });
        next += 2;
    }
    out
}

/// A oneof's arms in ordinal order, which is the order their discriminant
/// values are assigned in: FlatBuffers numbers union members from 1, so
/// reordering the arms changes what every existing payload means. `fields` is
/// the message's fields, where the oneof's arms (by full name) are looked up.
pub fn union_arms<'a>(one: &Oneof, fields: &'a [Field]) -> Vec<&'a Field> {
    let mut arms: Vec<&Field> = one
        .fields
        .iter()
        .filter_map(|n| fields.iter().find(|f| &f.node == n))
        .filter(|f| !f.skip)
        .collect();
    arms.sort_by_key(|f| f.ordinal);
    arms
}
