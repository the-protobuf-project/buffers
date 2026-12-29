//! The declarations of the types: enums, structs, and what a map and a oneof need.

use super::Run;
use super::fields::{doc, entry};
use super::member::{case_enum, case_value};
use super::names::qualified;
use super::reach::holder;
use super::services::Sent;
use crate::emit::Buf;
use crate::graph::{Enum, Field, Kind, Message};

impl Run<'_> {
    /// Writes every type the methods use.
    pub(super) fn types(&mut self, b: &mut Buf, sent: &[Sent<'_>]) -> Result<(), String> {
        let schema = self.schema;
        for name in self.reached(sent)? {
            if let Some(e) = schema.enum_(&name) {
                self.enumeration(b, e)?;
            } else if let Some(m) = schema.message(&name).filter(|_| !self.empty(&name)) {
                self.structure(b, m)?;
            }
        }
        Ok(())
    }

    /// Writes an enum. Its values share the names of the program, so each has the name
    /// of the enum before its own.
    fn enumeration(&mut self, b: &mut Buf, e: &Enum) -> Result<(), String> {
        let name = qualified(&e.node);
        self.names.take(&name, &e.node)?;
        b.line("");
        doc(b, &e.doc);
        b.line(&format!("enum {name} {{"));
        b.indent();
        for v in e.values.iter().filter(|v| !v.skip) {
            let value = format!("{name}_{}", v.name);
            self.names.take(&value, &v.node)?;
            doc(b, &v.doc);
            b.line(&format!("{value} = {},", v.number));
        }
        b.outdent();
        b.line("}");
        Ok(())
    }

    /// Writes a message, after the enum of each of its oneofs and the entry of each of
    /// its maps.
    fn structure(&mut self, b: &mut Buf, m: &Message) -> Result<(), String> {
        let live = self.live(m);
        for o in &m.oneofs {
            let arms: Vec<&&Field> = live
                .iter()
                .filter(|f| f.oneof.as_deref() == Some(o.node.as_str()))
                .collect();
            if arms.is_empty() {
                continue;
            }
            let name = case_enum(o);
            self.names.take(&name, &o.node)?;
            let none = format!("{name}_NOT_SET");
            self.names.take(&none, &o.node)?;
            b.line("");
            b.line(&format!("/// Which arm of {} is set.", o.node));
            b.line(&format!("enum {name} {{"));
            b.line(&format!("  {none} = 0,"));
            for f in arms {
                let value = case_value(o, f);
                self.names.take(&value, &f.node)?;
                b.line(&format!("  {value} = {},", f.number));
            }
            b.line("}");
        }
        for f in live.iter().filter(|f| f.kind == Kind::Map) {
            self.entry(b, f)?;
        }
        let name = qualified(&m.node);
        self.names.take(&name, &m.node)?;
        b.line("");
        doc(b, &m.doc);
        b.line(&format!("struct {name} {{"));
        b.indent();
        self.members(b, m);
        b.outdent();
        b.line("}");
        Ok(())
    }

    /// Writes the key and the value of a map.
    fn entry(&mut self, b: &mut Buf, f: &Field) -> Result<(), String> {
        let name = entry(f);
        self.names.take(&name, &f.node)?;
        b.line("");
        b.line(&format!("/// One entry of {}.", f.node));
        b.line(&format!("struct {name} {{"));
        if let Some(key) = &f.map_key {
            b.line(&format!("  {};", self.member_line(key, "key")));
        }
        let held = holder(f);
        if held.kind != Kind::Message || !self.empty(&held.message) {
            b.line(&format!("  {};", self.member_line(held, "value")));
        }
        b.line("}");
        Ok(())
    }
}
