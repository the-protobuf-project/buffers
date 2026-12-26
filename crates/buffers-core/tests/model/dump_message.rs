//! The dump of a message, its resource, slots, fields and oneofs.

use super::line::Line;
use buffers_core::graph::{Field, Message, Oneof, Schema};

/// Writes a message, then its resource, held slots, fields, oneofs, nested
/// messages and enums.
pub fn message(out: &mut Vec<String>, s: &Schema, m: &Message) {
    out.push(
        Line::new("message")
            .s("node", &m.node)
            .s("name", &m.name)
            .s("package", &m.package)
            .s("file", &m.file)
            .s("doc", &m.doc)
            .s("layout", &m.layout.to_string())
            .n("capnp_id", m.capnp_id)
            .s("ros_name", &m.ros_name)
            .l("targets", &m.targets)
            .t("skip", m.skip)
            .t("original_order", m.original_order)
            .t("fbs_root", m.fbs_root)
            .t("map_entry", m.is_map_entry)
            .s("wellknown", m.well_known.name())
            .done(),
    );
    if let Some(r) = &m.resource {
        out.push(
            Line::new("resource")
                .s("message", &m.node)
                .s("type", &r.type_)
                .l("patterns", &r.patterns)
                .s("singular", &r.singular)
                .s("plural", &r.plural)
                .s("name_field", &r.name_field)
                .done(),
        );
    }
    for r in &m.reserved {
        let l = Line::new("reserved").s("message", &m.node);
        out.push(l.n("ordinal", r.ordinal).n("number", r.number).done());
    }
    for f in &m.fields {
        field(out, "field", &m.node, f);
    }
    for o in &m.oneofs {
        oneof(out, o);
    }
    for n in &m.nested {
        message(out, s, &s.messages[n]);
    }
    for e in &m.enums {
        super::dump_enum::enum_(out, &s.enums[e]);
    }
}

/// Writes one field; `kind` is `field`, `map-key` or `map-value`.
pub fn field(out: &mut Vec<String>, kind: &str, owner: &str, f: &Field) {
    let names: Vec<String> = f.behavior.iter().map(ToString::to_string).collect();
    out.push(
        Line::new(kind)
            .s("owner", owner)
            .s("node", &f.node)
            .n("number", f.number)
            .n("ordinal", f.ordinal)
            .s("ordinal_source", f.ordinal_source.name())
            .s("name", &f.name)
            .s("doc", &f.doc)
            .s("kind", f.kind.name())
            .s("message", &f.message)
            .s("enum", &f.enum_name)
            .s("wellknown", f.well_known.name())
            .t("repeated", f.repeated)
            .t("optional", f.optional)
            .s("oneof", f.oneof.as_deref().unwrap_or(""))
            .l("behavior", &names)
            .s("ref_type", &f.ref_type)
            .t("ref_child", f.ref_child)
            .s("format", &f.format)
            .t("skip", f.skip)
            .t("key", f.key)
            .t("shared", f.shared)
            .n("max_len", f.max_len)
            .n("fixed_len", f.fixed_len)
            .s("ros_default", &f.ros_default)
            .s("capnp_group", &f.capnp_group)
            .l("targets", &f.targets)
            .t("map_key_set", f.map_key.is_some())
            .t("map_value_set", f.map_value.is_some())
            .done(),
    );
    if let Some(k) = &f.map_key {
        field(out, "map-key", &f.node, k);
    }
    if let Some(v) = &f.map_value {
        field(out, "map-value", &f.node, v);
    }
}

/// Writes a oneof and its arms by field node.
fn oneof(out: &mut Vec<String>, o: &Oneof) {
    out.push(
        Line::new("oneof")
            .s("node", &o.node)
            .s("name", &o.name)
            .s("doc", &o.doc)
            .s("parent", &o.parent)
            .s("union_name", &o.union_name)
            .t("skip", o.skip)
            .l("arms", &o.fields)
            .done(),
    );
}
