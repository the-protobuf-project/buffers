//! The members of a struct: its fields, and its oneofs as unions.

use super::Run;
use super::fields::doc;
use super::names::{Members, ident, qualified};
use super::reach::holder;
use crate::emit::Buf;
use crate::graph::{Field, Kind, Message, Oneof};

/// The enum that says which arm of a oneof is set.
pub(super) fn case_enum(o: &Oneof) -> String {
    format!("{}_case", qualified(&o.node))
}

/// The value of that enum for an arm.
pub(super) fn case_value(o: &Oneof, f: &Field) -> String {
    format!("{}_{}", case_enum(o), f.name)
}

impl Run<'_> {
    /// Writes the members of a message in ordinal order, a oneof where its first arm is.
    pub(super) fn members(&mut self, b: &mut Buf, m: &Message) {
        self.report_hidden(m);
        let live = self.live(m);
        let own = live.iter().map(|f| ident(&f.name));
        let mut names = Members::with(own.chain(m.oneofs.iter().map(|o| ident(&o.name))));
        let mut done: Vec<&str> = Vec::new();
        for f in &live {
            let oneof = m
                .oneofs
                .iter()
                .find(|o| Some(o.node.as_str()) == f.oneof.as_deref());
            if let Some(o) = oneof {
                if !done.contains(&o.node.as_str()) {
                    done.push(&o.node);
                    let case = names.free(&format!("{}_case", o.name));
                    let arms: Vec<&Field> = live
                        .iter()
                        .copied()
                        .filter(|a| a.oneof == f.oneof)
                        .collect();
                    self.union(b, o, &case, &arms);
                }
                continue;
            }
            if self.carries_nothing(f) {
                continue;
            }
            doc(b, &f.doc);
            let blank = f.kind == Kind::Message && self.empty(&f.message);
            if f.optional && (blank || f.kind != Kind::Message) {
                b.line(&format!("bool {};", names.free(&format!("has_{}", f.name))));
            }
            if !blank {
                b.line(&format!("{};", self.member_line(f, &ident(&f.name))));
            }
        }
    }

    /// Writes a oneof: which arm is set, and the union of the arms. An arm without a
    /// value is in `default`, because the generated Python refuses a `case` of void.
    fn union(&self, b: &mut Buf, o: &Oneof, case: &str, arms: &[&Field]) {
        doc(b, &o.doc);
        b.line(&format!("{} {case};", case_enum(o)));
        let valued: Vec<&&Field> = arms
            .iter()
            .filter(|f| f.kind != Kind::Message || !self.empty(&f.message))
            .collect();
        // A union needs an arm with a value.
        if valued.is_empty() {
            return;
        }
        b.line(&format!("union ({case}) {{"));
        b.indent();
        for f in valued {
            b.line(&format!("case {}:", case_value(o, f)));
            b.indent();
            doc(b, &f.doc);
            b.line(&format!("{};", self.member_line(f, &ident(&f.name))));
            b.outdent();
        }
        b.line("default:");
        b.line("  void");
        b.outdent();
        b.line(&format!("}} {};", ident(&o.name)));
    }

    /// Warns about the fields that are left out because their type is, and those that
    /// repeat a message with nothing in it.
    fn report_hidden(&mut self, m: &Message) {
        for f in &m.fields {
            if !self.wanted(m, f) {
                continue;
            }
            let held = holder(f);
            if !self.type_visible(f) {
                let name = [&held.message, &held.enum_name]
                    .map(String::as_str)
                    .concat();
                let text =
                    format!("its type {name} is left out of eRPC, so the field is left out too");
                self.warn(&f.node, text, "leave the field out too, with (buffers.v1.field).skip or its targets, or let the type in");
            } else if f.repeated && self.carries_nothing(f) {
                let text = format!(
                    "{} has no field, and eRPC has no empty struct, so the list is left out",
                    held.message
                );
                self.warn(
                    &f.node,
                    text,
                    "send the number of elements in an integer field",
                );
            }
        }
    }
}
