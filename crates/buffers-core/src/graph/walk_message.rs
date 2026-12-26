//! Walks messages and their fields, with the oneofs and map entries that
//! every target has to rewrite.

use super::builder::{Builder, Cx, Res, opt};
use super::helpers::doc_of;
use super::walk_enum::last_segment;
use super::walk_field::Oneofs;
use super::{Message, Oneof};
use crate::capnpid::{derive_type_id, resolve_capnp_id};
use crate::ledger::{ReservedRange, or_default};
use crate::naming::pascal_go;
use crate::options::{AnnotationReader, Behavior, OneofAnnotations, Resource, oneof_from_bytes};
use crate::wellknown::classify;
use kiln_abi::irv1;
use std::collections::{HashMap, HashSet};

/// A nested message or a map entry, at the place its source starts.
enum Nested<'a> {
    /// A message declared inside.
    Declared(&'a irv1::Message),
    /// The entry of the map field at that place.
    Entry(&'a irv1::Field),
}

impl Builder<'_> {
    /// Walks one message and everything declared inside it, and returns its full name.
    pub(super) fn message(&mut self, m: &irv1::Message, cx: &Cx) -> Res<String> {
        let full = m.node.name.clone();
        let opts = opt(self.anno.read_message(&m.node.options))?;
        let name = last_segment(&full).to_string();
        let doc = |c: &str| {
            if cx.generate {
                doc_of(c)
            } else {
                String::new()
            }
        };
        let resource = m.resource.as_ref().map(|r| Resource {
            type_: r.node.name.clone(),
            patterns: r.patterns.clone(),
            singular: r.singular.clone(),
            plural: r.plural.clone(),
            name_field: String::new(),
        });
        let mut msg = Message {
            node: full.clone(),
            name: name.clone(),
            package: cx.package.to_string(),
            file: cx.path.to_string(),
            doc: doc(&m.node.comment),
            layout: opts.layout,
            capnp_id: resolve_capnp_id(opts.capnp_id, || derive_type_id(&full)),
            ros_name: or_default(&opts.ros_name, &name).to_string(),
            targets: opts.targets.clone(),
            skip: opts.skip,
            original_order: opts.original_order,
            fbs_root: opts.fbs_root,
            fields: Vec::new(),
            oneofs: Vec::new(),
            reserved: Vec::new(),
            nested: Vec::new(),
            enums: Vec::new(),
            is_map_entry: false,
            resource,
            well_known: classify(&full),
            reserved_ranges: m
                .reserved
                .iter()
                .map(|r| ReservedRange {
                    start: r.first,
                    end: r.last,
                })
                .collect(),
        };
        let oneofs = self.walk_oneofs(m, &mut msg)?;
        for f in &m.fields {
            let field = self.field(f, &full, cx, &oneofs)?;
            if let Some(i) = field.oneof.as_ref().and_then(|_| oneofs.real.get(&f.oneof)) {
                msg.oneofs[*i].fields.push(field.node.clone());
            }
            msg.fields.push(field);
        }
        // Fields are stored in ordinal order, which is ascending proto field
        // number, so no target has to remember to sort.
        msg.fields.sort_by_key(|f| f.number);
        if let Some(r) = msg.resource.as_mut() {
            let id = msg.fields.iter().find(|f| f.has(Behavior::Identifier));
            // AIP-122 says the field is `name`; IDENTIFIER is the authority, but a
            // resource that declares neither still has to be addressable.
            r.name_field = id.map_or("name", |f| f.name.as_str()).to_string();
        }
        self.owner.insert(full.clone(), cx.path.to_string());
        let mut at: Vec<(i64, Nested)> = m
            .messages
            .iter()
            .map(|n| (offset(&n.node), Nested::Declared(n)))
            .collect();
        at.extend(
            m.fields
                .iter()
                .filter(|f| f.cardinality == "map")
                .map(|f| (offset(&f.node), Nested::Entry(f))),
        );
        at.sort_by_key(|(o, _)| *o);
        for (_, n) in at {
            let node = match n {
                Nested::Declared(n) => self.message(n, cx)?,
                Nested::Entry(f) => self.map_entry(f, &full, cx),
            };
            msg.nested.push(node);
        }
        for e in &m.enums {
            msg.enums.push(self.enum_(e, cx)?);
        }
        self.messages.insert(full.clone(), msg);
        Ok(full)
    }

    /// Makes the oneofs of a message. The synthetic ones that proto3
    /// `optional` generates are presence rather than a union: rendering them
    /// as one would put a spurious single-armed union in every schema.
    fn walk_oneofs(&self, m: &irv1::Message, msg: &mut Message) -> Res<Oneofs> {
        let mut out = Oneofs {
            real: HashMap::new(),
            synthetic: HashSet::new(),
        };
        for o in &m.oneofs {
            if o.synthetic {
                out.synthetic.insert(o.name.clone());
                continue;
            }
            let node = format!("{}.{}", msg.node, o.name);
            let opts = match self.gap.option(&node) {
                Some(b) => opt(oneof_from_bytes(b))?,
                None => OneofAnnotations::default(),
            };
            out.real.insert(o.name.clone(), msg.oneofs.len());
            msg.oneofs.push(Oneof {
                doc: self.gap.doc(&node),
                parent: msg.node.clone(),
                union_name: or_default(
                    &opts.union_name,
                    &format!("{}{}", msg.name, pascal_go(&o.name)),
                )
                .to_string(),
                skip: opts.skip,
                fields: Vec::new(),
                name: o.name.clone(),
                node,
            });
        }
        Ok(out)
    }
}

/// Where the declaration starts in its file, or past every other one when the
/// IR gives no span.
fn offset(n: &irv1::Node) -> i64 {
    n.span.map_or(i64::MAX, |s| s.start.offset)
}
