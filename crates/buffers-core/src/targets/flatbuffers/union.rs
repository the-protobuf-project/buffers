//! Renders the two proto constructs FlatBuffers has no direct form for: a map,
//! which becomes a vector of keyed entry tables, and a oneof, which becomes a
//! union with a wrapper table per non-table arm. Both keep something beyond the
//! data: the map its lookup, the union its discriminant.

use super::plan::union_arms;
use super::run::Run;
use crate::emit::Buf;
use crate::graph::{Field, File, Kind, Message, allows};
use crate::naming::pascal;
use crate::options::Layout;
use crate::wellknown::WellKnown;

impl Run<'_> {
    /// Emits the keyed entry table each map field is rewritten into. `(key)`
    /// gives flatc a binary search over a sorted vector, and is legal on every
    /// proto map key type.
    pub fn map_entries(&mut self, b: &mut Buf, f: &File, m: &Message) {
        for field in &m.fields {
            if field.kind != Kind::Map || field.skip || !allows(&field.targets, "flatbuffers") {
                continue;
            }
            let (Some(key), Some(value)) = (&field.map_key, &field.map_value) else {
                continue;
            };
            let (key_type, diag) = self.base_type(key, f);
            self.collect(diag);
            let (val_type, diag) = self.base_type(value, f);
            self.collect(diag);

            b.line("");
            b.linef(format_args!(
                "/// Entry of {}.{}, which is a proto map.",
                m.name, field.name
            ));
            b.line("/// FlatBuffers has no map type; a vector of tables with a (key) field is the");
            b.line("/// idiom, and it keeps the lookup rather than only the data.");
            b.block(
                &format!("table {} {{", self.map_entry_name(field)),
                "}",
                |b| {
                    b.linef(format_args!("key:{key_type} (key);"));
                    b.linef(format_args!("value:{val_type};"));
                },
            );
        }
    }

    /// Emits each oneof's union declaration and the wrapper tables its arms need.
    /// A union may only hold tables, so every arm that is not already one (a
    /// scalar, a string, an enum or a struct) is boxed. Boxing structs too is
    /// deliberate: older flatc rejects a struct arm.
    pub fn union_types(&mut self, b: &mut Buf, f: &File, m: &Message) {
        for one in &m.oneofs {
            if one.skip {
                continue;
            }
            let arms = union_arms(one, &m.fields);
            if arms.is_empty() {
                continue;
            }
            let mut members = Vec::with_capacity(arms.len());
            for arm in arms {
                if let Some(table) = self.arm_is_table(arm) {
                    members.push(table);
                    continue;
                }
                let wrapper = format!("{}{}", one.union_name, pascal(&arm.name));
                let (typ, diag) = self.field_type(arm, f);
                self.collect(diag);
                b.line("");
                b.linef(format_args!(
                    "/// Wrapper for the {} arm of {}.{}.",
                    crate::diag::go_quote(&arm.name),
                    m.name,
                    one.name
                ));
                b.line(
                    "/// A FlatBuffers union may only hold tables, so a non-table arm is boxed.",
                );
                b.block(&format!("table {wrapper} {{"), "}", |b| {
                    b.linef(format_args!("value:{typ};"));
                });
                members.push(wrapper);
            }
            b.line("");
            b.doc("///", &one.doc);
            b.line("/// Arms are ordered by proto field number: a FlatBuffers union's");
            b.line("/// discriminants are positional, so appending is safe and reordering is not.");
            b.linef(format_args!(
                "union {} {{ {} }}",
                one.union_name,
                members.join(", ")
            ));
        }
    }

    /// Whether a oneof arm already refers to a table, and its name if so. The
    /// name is qualified from the referent's own file, so it is always bare.
    fn arm_is_table(&self, arm: &Field) -> Option<String> {
        if arm.kind != Kind::Message || arm.repeated || arm.well_known != WellKnown::None {
            return None;
        }
        let target = self.schema.message(&arm.message)?;
        if target.layout != Layout::Table {
            return None;
        }
        let file = self.schema.files.iter().find(|f| f.path == target.file);
        let ns = file.map_or(target.package.as_str(), |f| f.namespace.as_str());
        let from = File {
            namespace: ns.to_string(),
            ..File::default()
        };
        Some(self.qualify(&arm.message, &from))
    }
}
