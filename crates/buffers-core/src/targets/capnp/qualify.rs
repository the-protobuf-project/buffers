//! Turns a proto type name into the reference a Cap'n Proto file writes for it,
//! and substitutes the google.protobuf types that have no equivalent here.

use super::names::type_name;
use super::prelude::{Prelude, prelude_ref};
use super::run::Run;
use super::types::scalar;
use crate::diag::{Diagnostic, Rule};
use crate::graph::{Field, File, Kind, wrapper_kind};
use crate::wellknown::WellKnown;

impl Run<'_> {
    /// Projects a message-typed field, substituting the well-known types.
    pub fn message_type(&mut self, f: &Field, from: &File) -> (String, Option<Diagnostic>) {
        // A proto3 wrapper exists to express presence. Cap'n Proto gives every
        // pointer a natural absent state and every scalar a default, so the box
        // buys nothing and is unwrapped.
        if let Some(wrapped) = wrapper_kind(f.well_known) {
            if let Some(got) = scalar(wrapped) {
                return (got.to_string(), None);
            }
            match wrapped {
                Kind::String => return ("Text".to_string(), None),
                Kind::Bytes => return ("Data".to_string(), None),
                _ => {}
            }
        }
        let mut need = |p: Prelude, name: &str| {
            self.needed.insert(p);
            self.file_needs.insert(p);
            (prelude_ref(name), None)
        };
        match f.well_known {
            WellKnown::Timestamp => need(Prelude::Timestamp, "Timestamp"),
            WellKnown::Duration => need(Prelude::Duration, "Duration"),
            WellKnown::Any => need(Prelude::Any, "Any"),
            WellKnown::Empty => ("Void".to_string(), None),
            WellKnown::FieldMask => ("List(Text)".to_string(), None),
            // AnyPointer is the honest rendering: the schema does not know the
            // shape. It is not a good outcome, so it is reported.
            WellKnown::Struct | WellKnown::Value | WellKnown::ListValue => (
                "AnyPointer".to_string(),
                Some(Diagnostic {
                    rule: Rule::Target,
                    node: f.node.clone(),
                    message: format!(
                        "{} is dynamically typed; Cap'n Proto has no equivalent and the field \
                         is emitted as AnyPointer, which no generated accessor can interpret",
                        f.well_known.name()
                    ),
                    hint: "model the payload as a message if its shape is known".to_string(),
                }),
            ),
            _ => (self.qualify(&f.message, from), None),
        }
    }

    /// The path of the file declaring a named type.
    fn owner_of(&self, full_name: &str) -> Option<&str> {
        if let Some(m) = self.schema.message(full_name) {
            return Some(self.schema.file_of_message(m).map_or(&m.file, |f| &f.path));
        }
        let e = self.schema.enum_(full_name)?;
        Some(self.schema.file_of_enum(e).map_or(&e.file, |f| &f.path))
    }

    /// Renders a reference to a named type. A type in another file is reached
    /// through the `using` alias the importing file declares.
    pub fn qualify(&self, full_name: &str, from: &File) -> String {
        let owner = self.owner_of(full_name);
        let mut local = type_name(short_name(full_name));
        // A nested proto message is a nested struct, so a reference to it names
        // the enclosing type as well.
        if owner.is_some() {
            let path = self.nested_path(full_name);
            if !path.is_empty() {
                local = path;
            }
        }
        match owner {
            Some(path) if path != from.path => format!("{}.{local}", self.alias_for(path)),
            _ => local,
        }
    }

    /// A nested type's dotted path within its file, or empty when top-level.
    fn nested_path(&self, full_name: &str) -> String {
        let pkg = match (self.schema.message(full_name), self.schema.enum_(full_name)) {
            (Some(m), _) => &m.package,
            (None, Some(e)) => &e.package,
            (None, None) => return String::new(),
        };
        let rest = full_name
            .strip_prefix(&format!("{pkg}."))
            .unwrap_or(full_name);
        let parts: Vec<&str> = rest.split('.').collect();
        if parts.len() == 1 {
            return String::new();
        }
        let named: Vec<String> = parts.into_iter().map(type_name).collect();
        named.join(".")
    }
}

/// The last dotted segment of a full proto name.
pub(super) fn short_name(full_name: &str) -> &str {
    full_name.rsplit_once('.').map_or(full_name, |(_, s)| s)
}

/// A full proto name with its last segment removed.
pub(super) fn parent_of(full_name: &str) -> &str {
    full_name.rsplit_once('.').map_or(full_name, |(p, _)| p)
}
