//! Renders a message as a Cap'n Proto struct and lays out its slots.

use super::names::{member, type_name};
use super::run::Run;
use super::select::allows;
use crate::diag::{Diagnostic, Rule, go_quote};
use crate::emit::Buf;
use crate::graph::{Field, File, Message};
use crate::ledger::Slot;
use crate::options::Layout;
use std::collections::BTreeSet;

/// One thing that holds an ordinal: a field or a reserved placeholder.
struct Entry<'a> {
    /// The ordinal it holds.
    ordinal: i32,
    /// The field, unless this is a placeholder.
    field: Option<&'a Field>,
    /// The reserved slot, unless this is a field.
    slot: Option<&'a Slot>,
}

impl Run<'_> {
    /// Renders a message, its nested types, and the entry structs its map
    /// fields need.
    pub fn struct_of(&mut self, b: &mut Buf, f: &File, m: &Message) {
        let schema = self.schema;
        b.doc("#", &m.doc);
        if m.layout == Layout::Struct {
            b.line("# Declared LAYOUT_STRUCT. Cap'n Proto has no table/struct distinction —");
            b.line("# every struct is already a flat, fixed-offset record — so the layout option");
            b.line("# changes nothing here. It is honoured by the FlatBuffers target.");
        }
        let open = format!("struct {} @0x{:016x} {{", type_name(&m.name), m.capnp_id);
        b.block(&open, "}", |b| {
            self.struct_fields(b, f, m);
            for nested in m.nested.iter().filter_map(|n| schema.message(n)) {
                if nested.skip || nested.is_map_entry || !allows(&nested.targets) {
                    continue;
                }
                b.line("");
                self.struct_of(b, f, nested);
            }
            for e in m.enums.iter().filter_map(|n| schema.enum_(n)) {
                if e.skip {
                    continue;
                }
                b.line("");
                self.enum_(b, e);
            }
            for entry in map_entries(m) {
                b.line("");
                self.map_entry(b, f, entry);
            }
        });
    }

    /// Renders a struct's fields, unions and reserved placeholders in ordinal
    /// order, then checks the result is a legal Cap'n Proto ordinal space.
    fn struct_fields(&mut self, b: &mut Buf, f: &File, m: &Message) {
        let mut entries: Vec<Entry<'_>> = Vec::new();
        for fl in &m.fields {
            let ordinal = fl.ordinal;
            entries.push(Entry {
                ordinal,
                field: Some(fl),
                slot: None,
            });
        }
        for s in &m.reserved {
            entries.push(Entry {
                ordinal: s.ordinal,
                field: None,
                slot: Some(s),
            });
        }
        entries.sort_by_key(|e| e.ordinal);

        let mut used = BTreeSet::new();
        let mut seen_union = BTreeSet::new();
        for e in entries {
            if let Some(s) = e.slot {
                // Cap'n Proto has no `reserved`. A Void field occupies no data
                // bits and no pointer, so it holds the ordinal open at no cost.
                b.linef(format_args!(
                    "# proto field {} was removed and reserved; this holds its ordinal.",
                    s.number
                ));
                b.linef(format_args!("removed{} @{} :Void;", s.number, e.ordinal));
                used.insert(e.ordinal);
                continue;
            }
            let Some(fl) = e.field else { continue };
            let one = fl
                .oneof
                .as_ref()
                .and_then(|n| m.oneofs.iter().find(|o| &o.node == n));
            if fl.skip || !allows(&fl.targets) {
                let q = go_quote(&fl.name);
                b.linef(format_args!(
                    "# {q} is excluded from this target; this holds its ordinal."
                ));
                b.linef(format_args!("excluded{} @{} :Void;", fl.number, e.ordinal));
                used.insert(e.ordinal);
            } else if let Some(one) = one {
                if seen_union.contains(&one.name) || one.skip {
                    if one.skip {
                        b.linef(format_args!("excluded{} @{} :Void;", fl.number, e.ordinal));
                        used.insert(e.ordinal);
                    }
                    continue;
                }
                seen_union.insert(one.name.clone());
                self.union(b, f, m, one, &mut used);
            } else {
                self.field(b, f, fl);
                used.insert(e.ordinal);
            }
        }
        self.check_contiguous(m, &used);
    }

    /// Renders one ordinary field.
    pub fn field(&mut self, b: &mut Buf, f: &File, fl: &Field) {
        let (typ, diag) = self.field_type(fl, f);
        self.collect(diag);
        b.doc("#", &fl.doc);
        // AIP REQUIRED has no Cap'n Proto expression, so it is noted rather than
        // dropped silently. One line, not three: on an AIP-shaped schema most
        // fields carry a behavior.
        if fl.required() {
            b.line("# REQUIRED (AIP-203); Cap'n Proto cannot enforce it.");
        }
        b.linef(format_args!("{} @{} :{typ};", member(&fl.name), fl.ordinal));
    }

    /// Verifies the struct's ordinals run 0..N-1 with no gaps. The message names
    /// the struct and the missing ordinal, where capnp names a line of output.
    fn check_contiguous(&mut self, m: &Message, used: &BTreeSet<i32>) {
        let Some(&max) = used.last() else { return };
        let missing: Vec<String> = (0..=max)
            .filter(|i| !used.contains(i))
            .map(|i| i.to_string())
            .collect();
        if missing.is_empty() {
            return;
        }
        let verb = if missing.len() == 1 { "is" } else { "are" };
        self.diags.push(Diagnostic {
            rule: Rule::Ordinal,
            node: m.node.clone(),
            message: format!(
                "Cap'n Proto requires ordinals 0..{max} with no gaps; [{}] {verb} unused",
                missing.join(" ")
            ),
            hint: "an explicit (buffers.v1.field).ordinal left a hole; remove the pin and let the ordinal be derived".to_string(),
        });
    }
}

/// The map fields of a message that need an entry struct.
pub(super) fn map_entries(m: &Message) -> Vec<&Field> {
    let keep = |f: &&Field| f.kind == crate::graph::Kind::Map && !f.skip && allows(&f.targets);
    m.fields.iter().filter(keep).collect()
}
