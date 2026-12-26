//! The dump of an enum, a service and their members.

use super::line::Line;
use buffers_core::graph::{Enum, IntWidthExt, Service};

/// Writes an enum and its values.
pub fn enum_(out: &mut Vec<String>, e: &Enum) {
    out.push(
        Line::new("enum")
            .s("node", &e.node)
            .s("name", &e.name)
            .s("package", &e.package)
            .s("file", &e.file)
            .s("doc", &e.doc)
            .s("underlying", e.underlying.name())
            .n("underlying_code", e.underlying.code())
            .t("bit_flags", e.bit_flags)
            .t("skip", e.skip)
            .done(),
    );
    for v in &e.values {
        out.push(
            Line::new("value")
                .s("enum", &e.node)
                .s("node", &v.node)
                .s("name", &v.name)
                .n("number", v.number)
                .n("ordinal", v.ordinal)
                .s("ordinal_source", v.ordinal_source.name())
                .s("doc", &v.doc)
                .t("skip", v.skip)
                .done(),
        );
    }
}

/// Writes a service and its methods.
pub fn service(out: &mut Vec<String>, s: &Service) {
    out.push(
        Line::new("service")
            .s("node", &s.node)
            .s("name", &s.name)
            .s("package", &s.package)
            .s("file", &s.file)
            .s("doc", &s.doc)
            .t("capnp_interface", s.capnp_interface)
            .n("capnp_id", s.capnp_id)
            .t("ros_service", s.ros_service)
            .l("targets", &s.targets)
            .t("skip", s.skip)
            .done(),
    );
    for m in &s.methods {
        out.push(
            Line::new("method")
                .s("service", &s.node)
                .s("node", &m.node)
                .s("name", &m.name)
                .s("doc", &m.doc)
                .s("input", m.input.as_deref().unwrap_or(""))
                .s("output", m.output.as_deref().unwrap_or(""))
                .t("client_stream", m.client_stream)
                .t("server_stream", m.server_stream)
                .s("transport", &m.transport.to_string())
                .s("topic", &m.topic)
                .s("ros_name", &m.ros_name)
                .n("ordinal", m.ordinal)
                .s("ordinal_source", m.ordinal_source.name())
                .s("pattern", &m.pattern)
                .l("targets", &m.targets)
                .t("skip", m.skip)
                .done(),
        );
    }
}
