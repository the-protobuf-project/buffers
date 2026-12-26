//! `.msg` files: one per message, one per enum, and one per map field.
//!
//! ROS has no nested types and no enums, so each of those becomes a file of its
//! own, which is why a single proto file can produce a dozen of them.

use super::Run;
use super::names::field_name;
use super::select::{allows, finish, msg_path};
use crate::diag::{Diagnostic, Rule, go_quote};
use crate::emit::Buf;
use crate::graph::{Enum, File, Kind, Message};

impl Run<'_> {
    /// Renders every artifact one proto file contributes.
    pub(super) fn file(&mut self, f: &File) {
        let messages: Vec<&Message> = self.flatten_messages(f);
        for m in messages {
            self.message(f, m);
        }
        let enums: Vec<&Enum> = self.flatten_enums(f);
        for e in enums {
            self.enum_(f, e);
        }
        for s in &f.services {
            if s.skip || !allows(&s.targets) {
                continue;
            }
            self.service(f, s);
        }
    }

    /// The start of every file: banner and a blank line.
    pub(super) fn head(&self, source: &str) -> Buf {
        let mut b = Buf::new();
        b.raw(&self.banner(source));
        b.line("");
        b
    }

    /// Renders one `.msg` file, then the entries of its map fields.
    fn message(&mut self, f: &File, m: &Message) {
        let mut b = self.head(&f.path);
        b.doc("#", &m.doc);
        if !m.doc.is_empty() {
            b.line("");
        }
        self.fields(&mut b, f, m);
        let name = self.message_ros_name(&m.node);
        self.sink(msg_path(&f.ros_package, &name.type_name), finish(&b));
        self.map_entries(f, m);
    }

    /// Renders a message's fields, its oneof discriminants, and the notes that
    /// explain what ROS dropped.
    pub(super) fn fields(&mut self, b: &mut Buf, f: &File, m: &Message) {
        // A oneof has no ROS form: the arms are ordinary fields beside a constant
        // block naming which one is set, which is advisory.
        for one in m.oneofs.iter().filter(|o| !o.skip) {
            let arms = self.live_arms(m, one);
            if arms.is_empty() {
                continue;
            }
            let prefix = field_name(&one.name).to_uppercase();
            self.diags.push(Diagnostic {
                rule: Rule::Target,
                node: one.node.clone(),
                message: format!(
                    "oneof {} has no ROS equivalent; its arms are emitted as ordinary fields with a {prefix}_CASE constant block, and nothing enforces that only one is set",
                    go_quote(&one.name)
                ),
                hint: "readers must check the case field; writers must set exactly one arm and the matching case".into(),
            });
            b.line(&format!(
                "# Discriminant for the {} oneof. ROS has no union, so this says which arm",
                go_quote(&one.name)
            ));
            b.line("# is meaningful; the arms themselves are ordinary fields below.");
            b.line(&format!("uint8 {prefix}_NOT_SET=0"));
            for (i, arm) in arms.iter().enumerate() {
                let arm_name = field_name(&arm.name).to_uppercase();
                b.line(&format!("uint8 {prefix}_{arm_name}={}", i + 1));
            }
            b.line(&format!("uint8 {}_case", field_name(&one.name)));
            b.line("");
        }
        for field in m.fields.iter().filter(|x| !x.skip && allows(&x.targets)) {
            let (typ, diag) = self.field_type(field, &f.ros_package);
            self.collect(diag);
            b.doc("#", &field.doc);
            if field.required() {
                b.line("# REQUIRED (AIP-203); ROS cannot enforce it.");
            }
            if field.repeated && field.fixed_len == 0 && field.max_len == 0 {
                b.line(
                    "# Unbounded sequence. Consider (buffers.v1.field).max_len if this message is",
                );
                b.line("# published on a real-time path.");
            }
            let mut line = format!("{typ} {}", field_name(&field.name));
            if !field.ros_default.is_empty() {
                line.push(' ');
                line.push_str(&field.ros_default);
            }
            b.line(&line);
        }
    }

    /// Emits the entry message each map field is rewritten into.
    fn map_entries(&mut self, f: &File, m: &Message) {
        for field in m
            .fields
            .iter()
            .filter(|x| x.kind == Kind::Map && !x.skip && allows(&x.targets))
        {
            let (Some(key), Some(value)) = (&field.map_key, &field.map_value) else {
                continue;
            };
            let (key_type, d) = self.base_type(key, &f.ros_package);
            self.collect(d);
            let (val_type, d) = self.base_type(value, &f.ros_package);
            self.collect(d);
            let mut b = self.head(&f.path);
            b.line(&format!(
                "# Entry of {}.{}, which is a proto map.",
                m.name, field.name
            ));
            b.line("# ROS has no map type and no keyed-array convention, so uniqueness and lookup");
            b.line("# are the reader's responsibility.");
            b.line("");
            b.line(&format!("{key_type} key"));
            b.line(&format!("{val_type} value"));
            let path = msg_path(&f.ros_package, &self.map_entry_name(field));
            self.sink(path, finish(&b));
        }
    }

    /// Renders a proto enum as its own constant-carrying message.
    fn enum_(&mut self, f: &File, e: &Enum) {
        let mut b = self.head(&f.path);
        b.doc("#", &e.doc);
        b.line("#");
        b.line("# ROS has no enum type. The values are typed constants and `value` carries one");
        b.line("# of them; a field elsewhere referring to this enum has this message as its");
        b.line("# type. Nothing constrains `value` to a declared constant.");
        b.line("");
        let typ = super::types::width(e.underlying);
        for v in e.values.iter().filter(|v| !v.skip) {
            b.doc("#", &v.doc);
            b.line(&format!("{typ} {}={}", v.name, v.number));
        }
        b.line("");
        b.line(&format!("{typ} value"));
        let name = self.enum_ros_name(&e.node);
        self.sink(msg_path(&f.ros_package, &name.type_name), finish(&b));
    }
}
