//! Renders a message as a table or a struct, and decides the attributes each
//! field carries.

use super::plan::{Planned, plan_slots};
use super::run::Run;
use super::types::scalar;
use crate::emit::Buf;
use crate::graph::{Field, File, Kind, Message, allows};
use crate::options::Layout;

impl Run<'_> {
    /// Renders one message as a table or a struct.
    pub fn record(&mut self, b: &mut Buf, f: &File, m: &Message) {
        b.doc("///", &m.doc);
        if m.layout == Layout::Struct {
            self.struct_body(b, f, m);
        } else {
            self.table_body(b, f, m);
        }
    }

    /// Renders a packed record: no ids, no defaults, no attributes, because its
    /// fields are positional and always present.
    fn struct_body(&mut self, b: &mut Buf, f: &File, m: &Message) {
        b.block(&format!("struct {} {{", m.name), "}", |b| {
            for field in &m.fields {
                if field.skip || !allows(&field.targets, "flatbuffers") {
                    continue;
                }
                let (typ, diag) = self.field_type(field, f);
                self.collect(diag);
                b.doc("///", &field.doc);
                b.linef(format_args!("{}:{typ};", field.name));
            }
        });
    }

    /// Renders an evolvable record, one line per planned slot.
    fn table_body(&mut self, b: &mut Buf, f: &File, m: &Message) {
        let attrs = if m.original_order {
            " (original_order)"
        } else {
            ""
        };
        b.block(&format!("table {}{attrs} {{", m.name), "}", |b| {
            for slot in plan_slots(&m.fields, &m.reserved, &m.oneofs) {
                match slot {
                    // `(deprecated)` keeps the vtable slot allocated and
                    // suppresses the accessor: "spoken for, do not read".
                    Planned::Placeholder { id, why } => {
                        b.linef(format_args!("/// {why}"));
                        b.linef(format_args!("__slot_{id}:byte (id: {id}, deprecated);"));
                    }
                    Planned::Union { oneof, id, .. } => {
                        b.doc("///", &oneof.doc);
                        b.linef(format_args!(
                            "{}:{} (id: {id});",
                            oneof.name, oneof.union_name
                        ));
                    }
                    Planned::Field { field, id } => {
                        let (typ, diag) = self.field_type(field, f);
                        self.collect(diag);
                        b.doc("///", &field.doc);
                        b.linef(format_args!(
                            "{}:{typ}{};",
                            field.name,
                            attributes(field, id)
                        ));
                    }
                }
            }
        });
    }
}

/// A table field's trailing attribute list.
fn attributes(f: &Field, id: i32) -> String {
    let mut attrs = vec![format!("id: {id}")];
    // `required` is only legal on a field stored as an offset; a scalar always
    // has a value, so AIP REQUIRED on an int is left to the doc comment.
    if f.required() && offset_typed(f) {
        attrs.push("required".to_string());
    }
    if f.key {
        attrs.push("key".to_string());
    }
    if f.shared && f.kind == Kind::String {
        attrs.push("shared".to_string());
    }
    // Explicit presence on a scalar is `= null`: an optional accessor rather
    // than a default of zero.
    let suffix = if f.optional && scalar(f.kind).is_some() {
        " = null"
    } else {
        ""
    };
    format!("{suffix} ({})", attrs.join(", "))
}

/// Whether a field is stored as an offset rather than inline, which is what
/// `required` may be applied to.
fn offset_typed(f: &Field) -> bool {
    f.repeated
        || matches!(
            f.kind,
            Kind::Map | Kind::String | Kind::Bytes | Kind::Message
        )
}
