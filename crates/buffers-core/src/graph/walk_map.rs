//! The synthetic message of a map field.
//!
//! The IR lists a map as one field and no entry message, but every target
//! rewrites the entry, and the descriptors protoc builds list it among the
//! nested messages. It is made here the way protoc makes it, so the graph holds
//! what the Go build saw.

use super::builder::{Builder, Cx};
use super::walk_enum::last_segment;
use super::{Field, Kind, Message};
use crate::capnpid::derive_type_id;
use crate::options::Layout;
use crate::wellknown::{WellKnown, classify};
use kiln_abi::irv1;

/// The name protoc gives the entry of a map field: the field name in upper
/// camel case, then `Entry`. A letter after an underscore, and the first
/// letter, become capitals; underscores are dropped; nothing else changes.
pub fn entry_name(field: &str) -> String {
    let mut out = String::with_capacity(field.len() + 5);
    let mut cap_next = true;
    for c in field.chars() {
        if c == '_' {
            cap_next = true;
        } else if cap_next {
            out.push(c.to_ascii_uppercase());
            cap_next = false;
        } else {
            out.push(c);
        }
    }
    out.push_str("Entry");
    out
}

/// The key or value half of a map entry, as a field. It never gets an
/// ordinal: a map entry's two slots are fixed at 0 and 1 by every target that
/// has to synthesize one.
pub(super) fn entry_field(name: &str, number: i32, kind: Kind, type_name: &str) -> Field {
    let mut f = Field::new("", name, number, kind);
    match kind {
        Kind::Message => {
            f.message = type_name.to_string();
            f.well_known = classify(type_name);
        }
        Kind::Enum => f.enum_name = type_name.to_string(),
        _ => {}
    }
    f
}

impl Builder<'_> {
    /// Makes the entry message of the map field `f` of the message `parent`,
    /// indexes it, and returns its full name.
    pub(super) fn map_entry(&mut self, f: &irv1::Field, parent: &str, cx: &Cx) -> String {
        let name = entry_name(last_segment(&f.node.name));
        let node = format!("{parent}.{name}");
        // protoc gives the key and the value of the entry the label optional,
        // which is an explicit presence only in proto2.
        let optional = cx.syntax == "proto2";
        let half = |n: &str, number: i32, kind: Kind, t: &str| {
            let mut field = entry_field(n, number, kind, t);
            field.node = format!("{node}.{n}");
            field.optional = optional;
            field
        };
        let key = half("key", 1, Kind::from_ir(&f.map_key), "");
        let value_kind = Kind::from_ir(&f.type_);
        let value = half("value", 2, value_kind, &f.type_name);
        let msg = Message {
            node: node.clone(),
            name: name.clone(),
            package: cx.package.to_string(),
            file: cx.path.to_string(),
            doc: String::new(),
            layout: Layout::Unspecified,
            capnp_id: derive_type_id(&node),
            ros_name: name,
            targets: Vec::new(),
            skip: false,
            original_order: false,
            fbs_root: false,
            fields: vec![key, value],
            oneofs: Vec::new(),
            reserved: Vec::new(),
            nested: Vec::new(),
            enums: Vec::new(),
            is_map_entry: true,
            resource: None,
            well_known: WellKnown::None,
            reserved_ranges: Vec::new(),
        };
        self.owner.insert(node.clone(), cx.path.to_string());
        self.messages.insert(node.clone(), msg);
        node
    }
}
