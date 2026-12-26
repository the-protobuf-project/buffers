//! The two constructs Cap'n Proto expresses natively but proto spells
//! differently: a oneof, which is a union here, and a map, which is not.
//!
//! A oneof is where Cap'n Proto fits proto best, same construct and
//! discriminant; a map is where it fits worst, having neither a map type nor a
//! keyed-list convention to keep the lookup.

use super::names::member;
use super::run::Run;
use super::select::allows;
use crate::capnpid::derive_type_id;
use crate::diag::go_quote;
use crate::emit::Buf;
use crate::graph::{Field, File, Message, Oneof};
use std::collections::BTreeSet;

impl Run<'_> {
    /// Renders a proto oneof as a named union. The arms keep their own ordinals
    /// in the enclosing struct's space.
    pub fn union(
        &mut self,
        b: &mut Buf,
        f: &File,
        m: &Message,
        one: &Oneof,
        used: &mut BTreeSet<i32>,
    ) {
        let found = one
            .fields
            .iter()
            .filter_map(|n| m.fields.iter().find(|x| &x.node == n));
        let mut arms: Vec<&Field> = found.filter(|a| !(a.skip || !allows(&a.targets))).collect();
        arms.sort_by_key(|a| a.ordinal);

        b.doc("#", &one.doc);
        if arms.len() < 2 {
            // A union needs two members. A one-armed oneof means "this field, or
            // nothing", which a plain optional field already says here.
            if let Some(arm) = arms.first() {
                let q = go_quote(&one.name);
                b.linef(format_args!(
                    "# oneof {q} has a single arm; Cap'n Proto requires two in a union, and a"
                ));
                b.line("# lone arm carries no more information than a plain field.");
                self.field(b, f, arm);
                used.insert(arm.ordinal);
            }
            return;
        }
        let open = format!("{} :union {{", member(&one.name));
        b.block(&open, "}", |b| {
            for arm in arms {
                let (typ, diag) = self.field_type(arm, f);
                self.collect(diag);
                b.doc("#", &arm.doc);
                b.linef(format_args!(
                    "{} @{} :{typ};",
                    member(&arm.name),
                    arm.ordinal
                ));
                used.insert(arm.ordinal);
            }
        });
    }

    /// Renders the two-field struct a proto map is rewritten into.
    pub fn map_entry(&mut self, b: &mut Buf, f: &File, field: &Field) {
        let (Some(key), Some(value)) = (&field.map_key, &field.map_value) else {
            return;
        };
        let (key_type, diag) = self.base_type(key, f);
        self.collect(diag);
        let (val_type, diag) = self.base_type(value, f);
        self.collect(diag);

        let name = member(&field.name);
        b.linef(format_args!(
            "# Entry of {name}, which is a proto map. Cap'n Proto has no map type and no"
        ));
        b.line("# keyed-list convention, so a list of pairs is the whole of what it can say:");
        b.line("# uniqueness and lookup are the reader's responsibility.");
        let id = derive_type_id(&format!("{}.entry", field.node));
        let open = format!("struct {} @0x{id:016x} {{", self.map_entry_name(field));
        b.block(&open, "}", |b| {
            b.linef(format_args!("key @0 :{key_type};"));
            b.linef(format_args!("value @1 :{val_type};"));
        });
    }
}
