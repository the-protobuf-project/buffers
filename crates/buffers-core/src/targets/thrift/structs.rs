//! Renders a message as a Thrift struct. The ids are the proto field numbers,
//! unmodified: this is the one target that never reads a field's ordinal.

use super::docs::doc;
use super::names::{ident, type_name};
use super::run::Run;
use super::select::{admits, live_oneofs};
use super::types::notes;
use crate::emit::Buf;
use crate::graph::{Field, File, Kind, Message};
use crate::options::Layout;
use std::collections::BTreeSet;

/// The requiredness modifier of a field, with a leading space, or nothing.
///
/// The mapping is proto3's presence rules: a bare scalar has none, while an
/// explicit `optional`, a message and a oneof arm do. `required` is never
/// emitted, as it is a permanent wire contract and AIP-203 REQUIRED is not.
pub fn modifier(f: &Field) -> &'static str {
    if f.repeated || f.kind == Kind::Map {
        return "";
    }
    if f.optional || f.oneof.is_some() || f.kind == Kind::Message {
        return " optional";
    }
    ""
}

impl Run<'_> {
    /// Renders one message.
    pub(super) fn struct_of(&mut self, b: &mut Buf, f: &File, m: &Message) {
        let mut ns = Vec::new();
        if m.layout == Layout::Struct {
            ns.push(
                "Declared LAYOUT_STRUCT. Thrift has one record kind and no fixed-offset \
                 variant, so the layout option changes nothing here; the FlatBuffers target honours it."
                    .to_string(),
            );
        }
        // Before the doc comment: Thrift attaches a `/** */` block to the
        // declaration that immediately follows it.
        reserved_note(b, m);
        doc(b, &m.doc, &ns);
        let open = format!("struct {} {{", type_name(&m.node, &m.package));
        b.block(&open, "}", |b| self.struct_fields(b, f, m));
    }

    /// Renders a struct's fields in proto field number order.
    fn struct_fields(&mut self, b: &mut Buf, f: &File, m: &Message) {
        let mut fields: Vec<&Field> = m.fields.iter().collect();
        fields.sort_by_key(|fl| fl.number);
        let unions = live_oneofs(m);
        let mut emitted = BTreeSet::new();
        for fl in fields {
            let one = fl.oneof.as_deref();
            if fl.skip || !admits(&fl.targets) {
                // The id stays unused; the comment keeps a reader from reusing it.
                b.line(&format!(
                    "# proto field {} ({}) is excluded from this target; the id stays unused.",
                    fl.number, fl.name
                ));
            } else if let Some(u) = one.and_then(|n| unions.iter().find(|u| u.node == n)) {
                if emitted.insert(u.node.as_str()) {
                    self.union_field(b, m, u);
                }
            } else if one.is_some_and(|n| m.oneofs.iter().any(|o| o.node == n && o.skip)) {
                continue;
            } else {
                self.field(b, f, fl);
            }
        }
    }

    /// Renders one ordinary field.
    fn field(&mut self, b: &mut Buf, f: &File, fl: &Field) {
        if !self.check_id(&fl.node, "field", fl.number) {
            return;
        }
        let (typ, diag) = self.field_type(fl, f);
        self.collect(diag);
        if typ.is_empty() {
            return;
        }
        doc(b, &fl.doc, &notes(fl));
        b.line(&format!(
            "{}:{} {} {}",
            fl.number,
            modifier(fl),
            typ,
            ident(&fl.name)
        ));
    }
}

/// Records the ids a removed field left behind, so nobody reuses one.
fn reserved_note(b: &mut Buf, m: &Message) {
    if m.reserved.is_empty() {
        return;
    }
    let mut numbers: Vec<i32> = m.reserved.iter().map(|s| s.number).collect();
    numbers.sort_unstable();
    let list: Vec<String> = numbers.iter().map(i32::to_string).collect();
    b.line(&format!(
        "# Reserved proto field ids: {}. Thrift has no `reserved` declaration and needs",
        list.join(", ")
    ));
    b.line("# none: an id here is the proto field number, so an unused one is simply unused");
    b.line("# and nothing after it shifts. Do not reassign them.");
}
