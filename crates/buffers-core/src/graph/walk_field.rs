//! Walks one field of a message, unfolding a map entry into its key and value.

use super::builder::{Builder, Cx, Res, opt};
use super::helpers::{doc_of, format_of};
use super::node::non_negative;
use super::walk_enum::last_segment;
use super::walk_map::entry_field;
use super::{Field, Kind};
use crate::options::{AnnotationReader, Behavior};
use crate::wellknown::classify;
use kiln_abi::irv1;
use std::collections::{HashMap, HashSet};

/// The oneofs of one message, as the fields look them up.
pub(super) struct Oneofs {
    /// The position in `Message::oneofs` of each real oneof, by its name.
    pub real: HashMap<String, usize>,
    /// The names of the synthetic oneofs that proto3 `optional` makes.
    pub synthetic: HashSet<String>,
}

/// The behavior a `google.api.field_behavior` name of the IR stands for.
fn behavior_of(name: &str) -> Option<Behavior> {
    Some(match name.to_ascii_lowercase().as_str() {
        "optional" => Behavior::Optional,
        "required" => Behavior::Required,
        "output_only" => Behavior::OutputOnly,
        "input_only" => Behavior::InputOnly,
        "immutable" => Behavior::Immutable,
        "unordered_list" => Behavior::UnorderedList,
        "non_empty_default" => Behavior::NonEmptyDefault,
        "identifier" => Behavior::Identifier,
        _ => return None,
    })
}

/// Whether the field has the `optional` keyword, which is what protoreflect's
/// `HasOptionalKeyword` says: a proto2 optional field outside a oneof, or a
/// proto3 field with a synthetic oneof. An edition says neither.
fn optional_keyword(
    syntax: &str,
    f: &irv1::Field,
    in_real_oneof: bool,
    in_synthetic: bool,
) -> bool {
    match syntax {
        "proto2" => f.cardinality == "optional" && !f.required && !in_real_oneof,
        "proto3" => in_synthetic,
        _ => false,
    }
}

impl Builder<'_> {
    /// Walks one field, unfolding a map entry into its key and value.
    pub(super) fn field(
        &mut self,
        f: &irv1::Field,
        parent: &str,
        cx: &Cx,
        oneofs: &Oneofs,
    ) -> Res<Field> {
        let opts = opt(self.anno.read_field(&f.node.options))?;
        let in_real = oneofs.real.contains_key(&f.oneof);
        let in_synthetic = oneofs.synthetic.contains(&f.oneof);
        let mut field = Field::new(
            &f.node.name,
            last_segment(&f.node.name),
            f.number,
            Kind::from_ir(&f.type_),
        );
        field.doc = if cx.generate {
            doc_of(&f.node.comment)
        } else {
            String::new()
        };
        field.repeated = f.cardinality == "repeated";
        field.optional = optional_keyword(cx.syntax, f, in_real, in_synthetic);
        field.behavior = f.behavior.iter().filter_map(|b| behavior_of(b)).collect();
        if let Some(r) = &f.reference {
            (field.ref_type, field.ref_child) = if r.child_type.is_empty() {
                (r.type_.clone(), false)
            } else {
                (r.child_type.clone(), true)
            };
        }
        field.format = opt(format_of(&f.node.options))?;
        field.skip = opts.skip;
        field.key = opts.key;
        field.shared = opts.shared;
        field.max_len = non_negative(opts.max_len);
        field.fixed_len = non_negative(opts.fixed_len);
        field.ros_default = opts.ros_default;
        field.capnp_group = opts.capnp_group;
        field.targets = opts.targets;
        field.ordinal = opts.ordinal;
        if f.cardinality == "map" {
            // Every target rewrites a map, so the entry is unfolded here into a
            // key and a value rather than left for four renderers to unfold.
            field.kind = Kind::Map;
            field.repeated = false;
            let key = entry_field("key", 1, Kind::from_ir(&f.map_key), "");
            field.map_key = Some(Box::new(key));
            let value = entry_field("value", 2, Kind::from_ir(&f.type_), &f.type_name);
            field.map_value = Some(Box::new(value));
        } else if field.kind == Kind::Message {
            field.message = f.type_name.clone();
            field.well_known = classify(&field.message);
        } else if field.kind == Kind::Enum {
            field.enum_name = f.type_name.clone();
        }
        if in_real {
            field.oneof = Some(format!("{parent}.{}", f.oneof));
        }
        Ok(field)
    }
}
