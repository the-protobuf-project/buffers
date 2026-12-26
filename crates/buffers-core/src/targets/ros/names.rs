//! Names: proto names onto ROS ones, and the substitutes for the
//! `google.protobuf` types ROS has no form for.
//!
//! The sanitizing is the part that matters: ROS's identifier rules are stricter
//! than proto's, so a legal proto field name can be an illegal ROS one, and the
//! failure lands in a consumer's colcon build rather than here.

use super::Run;
use super::types::scalar;
use crate::diag::{Diagnostic, Rule};
use crate::graph::{Field, File, Kind, wrapped_kind};
use crate::naming::pascal;
use crate::wellknown::WellKnown;

/// A ROS type reference: a package and a type name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RosName {
    /// The ROS package declaring the type, or empty when unqualified.
    pub package: String,
    /// The ROS type name.
    pub type_name: String,
}

/// Renders a type reference from a file of ROS package `from`: the package is
/// omitted within the same one.
pub fn qualify(name: &RosName, from: &str) -> String {
    if name.package.is_empty() || name.package == from {
        return name.type_name.clone();
    }
    format!("{}/{}", name.package, name.type_name)
}

/// Joins a nested type's path into one ROS type name: `Outer.Inner` is
/// `OuterInner`, which keeps two nested types from colliding on one file name.
pub fn flatten(full_name: &str, pkg: &str) -> String {
    let prefix = format!("{pkg}.");
    let rest = full_name.strip_prefix(prefix.as_str()).unwrap_or(full_name);
    rest.split('.').map(pascal).collect()
}

/// The last dotted segment of a full proto name.
fn short_name(full_name: &str) -> &str {
    full_name.rsplit_once('.').map_or(full_name, |(_, s)| s)
}

/// A full proto name with its last segment removed.
fn parent_of(full_name: &str) -> &str {
    full_name.rsplit_once('.').map_or(full_name, |(p, _)| p)
}

/// Lower-cases one character the way Go's `unicode.ToLower` does.
fn lower(c: char) -> char {
    let mut it = c.to_lowercase();
    match (it.next(), it.next()) {
        (Some(l), None) => l,
        _ => c,
    }
}

/// Sanitizes a proto field name into a legal ROS one: lower case, digits and
/// single underscores. A name that sanitizes away is `field`, and one that
/// starts with a digit gets a `field_` prefix.
pub fn field_name(s: &str) -> String {
    let mut b = String::new();
    let mut last_underscore = false;
    for c in s.chars().map(lower) {
        let is_underscore = c == '_';
        if is_underscore && (last_underscore || b.is_empty()) {
            continue;
        }
        if c.is_ascii_lowercase() || c.is_ascii_digit() || is_underscore {
            b.push(c);
            last_underscore = is_underscore;
        } else {
            b.push('_');
            last_underscore = true;
        }
    }
    let out = b.trim_end_matches('_');
    match out.bytes().next() {
        None => "field".into(),
        Some(d) if d.is_ascii_digit() => format!("field_{out}"),
        Some(_) => out.to_string(),
    }
}

impl Run<'_> {
    /// The ROS package of the file that declares a type, generated or only
    /// imported: Go's `m.File.ROSPackage`. Go would dereference a nil file;
    /// the graph always has one, so the default derived from the proto package
    /// is only a guard.
    fn package_of(&self, file: Option<&File>, proto_package: &str) -> String {
        match file {
            Some(f) => f.ros_package.clone(),
            None => proto_package.replace('.', "_"),
        }
    }

    /// The ROS name of a proto message.
    pub(super) fn message_ros_name(&self, full_name: &str) -> RosName {
        let Some(m) = self.schema.message(full_name) else {
            return RosName {
                package: String::new(),
                type_name: pascal(short_name(full_name)),
            };
        };
        let package = self.package_of(self.schema.file_of_message(m), &m.package);
        if !m.ros_name.is_empty() && m.ros_name != m.name {
            return RosName {
                package,
                type_name: pascal(&m.ros_name),
            };
        }
        RosName {
            package,
            type_name: flatten(full_name, &m.package),
        }
    }

    /// The ROS name of a proto enum, which is emitted as its own message.
    pub(super) fn enum_ros_name(&self, full_name: &str) -> RosName {
        let Some(e) = self.schema.enum_(full_name) else {
            return RosName {
                package: String::new(),
                type_name: pascal(short_name(full_name)),
            };
        };
        RosName {
            package: self.package_of(self.schema.file_of_enum(e), &e.package),
            type_name: flatten(full_name, &e.package),
        }
    }

    /// The generated entry message's name for a map field.
    pub(super) fn map_entry_name(&self, f: &Field) -> String {
        let owner = short_name(parent_of(&f.node));
        format!("{}{}Entry", pascal(owner), pascal(&f.name))
    }

    /// Projects a message-typed field, substituting the well-known types.
    pub(super) fn message_type(&self, f: &Field, from: &str) -> (String, Option<Diagnostic>) {
        if let Some(w) = f.well_known.wrapper() {
            // ROS has no optional: unwrapping loses the presence the wrapper carried.
            let wrapped = wrapped_kind(w);
            let mut got = scalar(wrapped).unwrap_or_default().to_string();
            if got.is_empty() {
                match wrapped {
                    Kind::String => got = "string".into(),
                    Kind::Bytes => got = "uint8[]".into(),
                    _ => {}
                }
            }
            let message = format!(
                "{} is unwrapped to {got}; ROS has no optional, so a reader cannot distinguish an unset value from the zero value",
                f.well_known.name()
            );
            return (got, Some(diag(Rule::Lint, f, message, "")));
        }
        let plain = |s: &str| (s.to_string(), None);
        match f.well_known {
            WellKnown::Timestamp => plain("builtin_interfaces/Time"),
            WellKnown::Duration => plain("builtin_interfaces/Duration"),
            WellKnown::FieldMask => plain("string[]"),
            WellKnown::Empty => plain("std_msgs/Empty"),
            WellKnown::Any | WellKnown::Struct | WellKnown::Value | WellKnown::ListValue => {
                let message = format!(
                    "{} has no ROS equivalent; the field is emitted as a string carrying its JSON encoding",
                    f.well_known.name()
                );
                let hint = "model the payload as a message if its shape is known";
                ("string".into(), Some(diag(Rule::Target, f, message, hint)))
            }
            _ => (qualify(&self.message_ros_name(&f.message), from), None),
        }
    }
}

/// A diagnostic about a field.
pub(super) fn diag(rule: Rule, f: &Field, message: String, hint: &str) -> Diagnostic {
    Diagnostic {
        rule,
        node: f.node.clone(),
        message,
        hint: hint.into(),
    }
}
