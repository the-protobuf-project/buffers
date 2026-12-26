//! Decides which messages are packed records and which are evolvable ones,
//! and rejects a packed layout that cannot be honoured.
//!
//! The eligibility rules are FlatBuffers' rules for a `struct`, the strictest of
//! the targets: a struct is a fixed-size inline blob, so every field has a size
//! known at schema time and none may be absent. A message that asks for
//! `LAYOUT_STRUCT` and does not qualify is an error naming the field that
//! disqualified it: quietly making it a table would produce a schema that
//! compiles and misses the point of the request.

use super::builder::Builder;
use super::{Kind, Message};
use crate::diag::{Diagnostic, Rule, go_quote};
use crate::ledger::or_default;
use crate::options::{Layout, Vocabulary};
use crate::wellknown::WellKnown;
use std::collections::{BTreeMap, HashMap, HashSet};

/// The walk that decides whether a message may be a fixed-size inline record.
struct Packer<'a> {
    /// Every message of the build.
    messages: &'a BTreeMap<String, Message>,
    /// The spellings of the options, for the reasons.
    vocab: &'a Vocabulary,
    /// What is known of each message already visited.
    memo: HashMap<String, bool>,
    /// The messages on the path being walked, to find a cycle.
    visiting: HashSet<String>,
}

impl Packer<'_> {
    /// Whether the message may be packed and, when it may not, the first reason.
    fn packable(&mut self, msg: &Message) -> (bool, String) {
        if let Some(&got) = self.memo.get(&msg.node) {
            let reason = if got {
                String::new()
            } else {
                format!("{} is not a fixed-size record", msg.name)
            };
            return (got, reason);
        }
        if self.visiting.contains(&msg.node) {
            // A message that transitively contains itself has no finite size. It
            // is legal proto, as the field is a pointer there, and simply cannot
            // be a packed record.
            return (
                false,
                format!("{} contains itself, so it has no fixed size", msg.name),
            );
        }
        self.visiting.insert(msg.node.clone());
        let (ok, reason) = self.packable_fields(msg);
        self.visiting.remove(&msg.node);
        self.memo.insert(msg.node.clone(), ok);
        (ok, reason)
    }

    /// The first reason the fields of a message disqualify it from a packed layout.
    fn packable_fields(&mut self, msg: &Message) -> (bool, String) {
        let no = |why: String| (false, why);
        if msg.is_map_entry {
            return no(
                "a map entry is synthesized per target and never emitted as a record".into(),
            );
        }
        if msg.resource.is_some() {
            // A resource is an evolvable API entity by construction: AIP-122 gives
            // it a string `name`, and AIP-134 expects fields to be added.
            return no(format!(
                "{} declares an AIP-123 resource, which is an evolvable entity by construction",
                msg.name
            ));
        }
        if let Some(o) = msg.oneofs.first() {
            return no(format!(
                "oneof {} needs a discriminant, which a fixed-size record has nowhere to put",
                go_quote(&o.name)
            ));
        }
        if !msg.reserved.is_empty() {
            return no(
                "a removed field's slot must be held open, which a fixed-size record cannot do"
                    .into(),
            );
        }
        for f in msg.fields.iter().filter(|f| !f.skip) {
            let n = go_quote(&f.name);
            if f.kind == Kind::Map {
                return no(format!("field {n} is a map, which is variable length"));
            } else if f.repeated && f.fixed_len == 0 {
                let what = or_default(&self.vocab.field_fixed_len, "declared fixed length");
                return no(format!(
                    "field {n} is repeated with no {what}, so its size is not known at schema time"
                ));
            } else if f.kind == Kind::String {
                return no(format!("field {n} is a string, which has no fixed size"));
            } else if f.kind == Kind::Bytes {
                return no(format!("field {n} is bytes, which has no fixed size"));
            } else if f.optional {
                return no(format!(
                    "field {n} has explicit presence, which a fixed-size record cannot express — every field is always there"
                ));
            } else if f.kind == Kind::Enum || f.kind.scalar() {
                continue;
            } else if f.kind == Kind::Message {
                if f.well_known != WellKnown::None {
                    return no(format!(
                        "field {n} is {}, which every target renders as an evolvable record",
                        f.well_known.name()
                    ));
                }
                let Some(child) = self.messages.get(&f.message) else {
                    return no(format!(
                        "field {n} references {}, which is not in this compilation unit",
                        f.message
                    ));
                };
                let (ok, reason) = self.packable(child);
                if !ok {
                    return no(format!(
                        "field {n} holds {}, which cannot be packed: {reason}",
                        child.name
                    ));
                }
            } else {
                return no(format!(
                    "field {n} is a {}, which has no fixed size",
                    f.kind
                ));
            }
        }
        (true, String::new())
    }
}

impl Builder<'_> {
    /// Assigns every message a concrete layout.
    ///
    /// Every message is resolved, imported ones included, because a generated
    /// schema has to know whether an imported message is a packed record before
    /// it can reference it. Only generated messages are reported on: a
    /// dependency that asks for a layout it cannot have is its own module's
    /// problem. Messages are visited in sorted node order so the diagnostics
    /// come out the same way on every run.
    pub(super) fn resolve_layouts(&mut self) {
        let mut packer = Packer {
            messages: &self.messages,
            vocab: &self.vocab,
            memo: HashMap::new(),
            visiting: HashSet::new(),
        };
        let mut layouts = Vec::new();
        let mut reports = Vec::new();
        for (node, msg) in &self.messages {
            let (ok, reason) = packer.packable(msg);
            let layout = match msg.layout {
                Layout::Struct => {
                    if !ok && self.generated.contains(&msg.file) {
                        reports.push(Diagnostic {
                            rule: Rule::Layout,
                            node: node.clone(),
                            message: format!("LAYOUT_STRUCT was requested but this message cannot be packed: {reason}"),
                            hint: "remove the layout option to emit an evolvable table, or move the disqualifying field into a separate message the struct references".into(),
                        });
                    }
                    if ok { Layout::Struct } else { Layout::Table }
                }
                // Table is the default even when the message would qualify:
                // inferring a packed layout would turn an ordinary proto edit
                // into a silent wire break, so a packed layout is only declared.
                Layout::Unspecified => Layout::Table,
                other => other,
            };
            layouts.push((node.clone(), layout));
        }
        self.pending.extend(reports);
        for (node, layout) in layouts {
            if let Some(m) = self.messages.get_mut(&node) {
                m.layout = layout;
            }
        }
    }
}
