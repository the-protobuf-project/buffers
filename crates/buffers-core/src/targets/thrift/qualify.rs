//! The reference a .thrift writes for a type: the file's own, another file's,
//! or one this plugin supplies on proto's behalf.

use super::names::{short_name, type_name};
use super::prelude::Prelude;
use super::run::Run;
use super::select::owner_of;
use super::types::{scalar, unsigned_diag};
use crate::diag::{Diagnostic, Rule};
use crate::graph::{Field, File, Kind, wrapper_kind};
use crate::wellknown::WellKnown;

impl Run<'_> {
    /// Projects a message-typed field, substituting the well-known types.
    pub(super) fn message_type(&mut self, f: &Field, from: &File) -> (String, Option<Diagnostic>) {
        if let Some(wrapped) = wrapper_kind(f.well_known) {
            // A wrapper expresses presence, which `optional` already does.
            if let Some((got, _)) = scalar(wrapped) {
                return (got.to_string(), unsigned_diag(f));
            }
            match wrapped {
                Kind::String => return ("string".to_string(), None),
                Kind::Bytes => return ("binary".to_string(), None),
                _ => {}
            }
        }
        let prelude = |r: &mut Self, p: Prelude, name: &str| {
            r.need_prelude(p);
            (r.prelude_ref(name), None)
        };
        match f.well_known {
            WellKnown::Timestamp => prelude(self, Prelude::Timestamp, "Timestamp"),
            WellKnown::Duration => prelude(self, Prelude::Duration, "Duration"),
            WellKnown::Empty => prelude(self, Prelude::Empty, "Empty"),
            WellKnown::Any => prelude(self, Prelude::Any, "Any"),
            WellKnown::FieldMask => ("list<string>".to_string(), None),
            WellKnown::Struct | WellKnown::Value | WellKnown::ListValue => (
                "string".to_string(),
                Some(Diagnostic {
                    rule: Rule::Target,
                    node: f.node.clone(),
                    message: format!(
                        "{} is dynamically typed and has no Thrift equivalent; the field is \
                         emitted as a string carrying its JSON encoding",
                        f.well_known.name()
                    ),
                    hint: "model the payload as a message if its shape is known, or accept the \
                           JSON round trip"
                        .to_string(),
                }),
            ),
            _ => (self.qualify(&f.message, from), None),
        }
    }

    /// A reference to a named type: bare in its own file, and through the base
    /// name of the including file otherwise.
    pub(super) fn qualify(&self, full_name: &str, from: &File) -> String {
        let Some((path, package)) = owner_of(self.schema, full_name) else {
            // A type the graph does not index: the short name is the best available.
            return short_name(full_name).to_string();
        };
        let local = type_name(full_name, package);
        if path == from.path {
            return local;
        }
        format!("{}.{local}", self.prefix_for(path))
    }
}
