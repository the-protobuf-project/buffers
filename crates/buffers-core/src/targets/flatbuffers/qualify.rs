//! Turns a proto type name into what a .fbs writes where the type is used, and
//! substitutes the google.protobuf types FlatBuffers has no form for.

use super::prelude::{PRELUDE_NAMESPACE, Prelude};
use super::run::Run;
use super::types::scalar;
use crate::diag::{Diagnostic, Rule};
use crate::graph::{Field, File, Kind, wrapper_kind};
use crate::naming::pascal;
use crate::wellknown::WellKnown;

impl Run<'_> {
    /// Projects a message-typed field, substituting the well-known types
    /// FlatBuffers cannot represent directly.
    pub fn message_type(&mut self, f: &Field, from: &File) -> (String, Option<Diagnostic>) {
        if let Some(wrapped) = wrapper_kind(f.well_known) {
            // A wrapper expresses presence, which FlatBuffers does natively with
            // `= null`; a string or bytes box is already nullable (an offset).
            let got = scalar(wrapped).unwrap_or(match wrapped {
                Kind::String => "string",
                Kind::Bytes => "[ubyte]",
                _ => "",
            });
            return (got.to_string(), None);
        }
        let prelude = |run: &mut Self, p: Prelude, name: &str| {
            run.need_prelude(p);
            (format!("{PRELUDE_NAMESPACE}.{name}"), None)
        };
        match f.well_known {
            WellKnown::Timestamp => prelude(self, Prelude::Timestamp, "Timestamp"),
            WellKnown::Duration => prelude(self, Prelude::Duration, "Duration"),
            WellKnown::Empty => prelude(self, Prelude::Empty, "Empty"),
            WellKnown::Any => prelude(self, Prelude::Any, "Any"),
            // A list of paths is a vector of strings; no record is needed.
            WellKnown::FieldMask => ("[string]".to_string(), None),
            // Dynamically typed JSON has no equivalent in a static schema.
            WellKnown::Struct | WellKnown::Value | WellKnown::ListValue => (
                "string".to_string(),
                Some(Diagnostic {
                    rule: Rule::Target,
                    node: f.node.clone(),
                    message: format!(
                        "{} is dynamically typed and has no FlatBuffers equivalent; the field is emitted as a string carrying its JSON encoding",
                        f.well_known.name()
                    ),
                    hint: "model the payload as a message if its shape is known, or accept the JSON round trip".into(),
                }),
            ),
            _ => (self.qualify(&f.message, from), None),
        }
    }

    /// The namespace of the file declaring a named type, or none when the graph
    /// does not know the type. A file that is only imported is not in the graph's
    /// file list, so its namespace is its package, the default.
    fn namespace_of(&self, full_name: &str) -> Option<String> {
        let (path, package) = match (self.schema.message(full_name), self.schema.enum_(full_name)) {
            (Some(m), _) => (&m.file, &m.package),
            (None, Some(e)) => (&e.file, &e.package),
            _ => return None,
        };
        let file = self.schema.files.iter().find(|f| &f.path == path);
        Some(file.map_or_else(|| package.clone(), |f| f.namespace.clone()))
    }

    /// Renders a reference to a named type: the bare name when the referent
    /// shares the referring file's namespace, the qualified one otherwise.
    pub fn qualify(&self, full_name: &str, from: &File) -> String {
        let name = full_name.rsplit('.').next().unwrap_or(full_name);
        match self.namespace_of(full_name) {
            Some(ns) if ns != from.namespace => format!("{ns}.{name}"),
            _ => name.to_string(),
        }
    }

    /// The generated entry table's name for a map field, derived from the
    /// owning message and the field so two maps in one schema cannot collide.
    pub fn map_entry_name(&self, f: &Field) -> String {
        let owner = f.node.rsplit_once('.').map_or(f.node.as_str(), |(o, _)| o);
        let owner = owner.rsplit('.').next().unwrap_or(owner);
        format!("{owner}{}Entry", pascal(&f.name))
    }
}
