//! The dump of a whole schema: files in order, the imported types it
//! indexes, the ledger it recorded and its diagnostics.

use super::dump_enum::{enum_, service};
use super::dump_message::message;
use super::line::Line;
use buffers_core::graph::{File, Message, Schema};
use std::collections::BTreeSet;

/// The model text of a schema, one node per line.
pub fn schema(s: &Schema) -> String {
    let mut out = Vec::new();
    for f in &s.files {
        file(&mut out, s, f);
    }
    index(&mut out, s);
    lock(&mut out, s);
    for (i, d) in s.diags.iter().enumerate() {
        out.push(
            Line::new("diag")
                .n("index", i)
                .s("rule", d.rule.name())
                .s("node", &d.node)
                .s("message", &d.message)
                .s("hint", &d.hint)
                .done(),
        );
    }
    out.iter().map(|l| format!("{l}\n")).collect()
}

/// Writes a file line, its computed imports, and its types.
fn file(out: &mut Vec<String>, s: &Schema, f: &File) {
    out.push(
        Line::new("file")
            .s("path", &f.path)
            .s("package", &f.package)
            .s("doc", &f.doc)
            .s("namespace", &f.namespace)
            .s("ros_package", &f.ros_package)
            .s("jvm_package", &f.jvm_package)
            .s("go_import", &f.go_import)
            .s("go_package", &f.go_package)
            .n("capnp_id", f.capnp_id)
            .s("identifier", &f.identifier)
            .s("extension", &f.extension)
            .l("includes", &f.includes)
            .t("generate", f.generate)
            .done(),
    );
    for (i, imp) in f.imports.iter().enumerate() {
        out.push(
            Line::new("import")
                .s("file", &f.path)
                .n("index", i)
                .s("path", imp)
                .done(),
        );
    }
    for m in &f.messages {
        message(out, s, &s.messages[m]);
    }
    for e in &f.enums {
        enum_(out, &s.enums[e]);
    }
    for sv in &f.services {
        service(out, sv);
    }
}

/// Marks a message, what it nests and its enums as declared by a generated file.
fn mark(own: &mut BTreeSet<String>, s: &Schema, m: &Message) {
    own.insert(m.node.clone());
    for n in &m.nested {
        mark(own, s, &s.messages[n]);
    }
    own.extend(m.enums.iter().cloned());
}

/// Writes the messages and enums the schema indexes that no generated file
/// declares, sorted by node, so references can be compared.
fn index(out: &mut Vec<String>, s: &Schema) {
    let mut own = BTreeSet::new();
    for f in &s.files {
        f.messages
            .iter()
            .for_each(|m| mark(&mut own, s, &s.messages[m]));
        own.extend(f.enums.iter().cloned());
    }
    for (n, m) in s.messages.iter().filter(|(n, _)| !own.contains(*n)) {
        out.push(
            Line::new("imported-message")
                .s("node", n)
                .s("file", &m.file)
                .s("layout", &m.layout.to_string())
                .t("map_entry", m.is_map_entry)
                .s("wellknown", m.well_known.name())
                .n("fields", m.fields.len())
                .done(),
        );
    }
    for (n, e) in s.enums.iter().filter(|(n, _)| !own.contains(*n)) {
        let l = Line::new("imported-enum").s("node", n).s("file", &e.file);
        out.push(l.n("values", e.values.len()).done());
    }
}

/// Writes the ledger this build recorded.
fn lock(out: &mut Vec<String>, s: &Schema) {
    out.push(Line::new("lock").n("version", s.lock.version).done());
    for m in &s.lock.messages {
        for e in &m.fields {
            let l = Line::new("lock-field").s("message", &m.node);
            out.push(
                l.n("number", e.number)
                    .n("ordinal", e.ordinal)
                    .s("name", &e.name)
                    .done(),
            );
        }
    }
    for en in &s.lock.enums {
        for e in &en.values {
            let l = Line::new("lock-value").s("enum", &en.node);
            out.push(
                l.n("number", e.number)
                    .n("ordinal", e.ordinal)
                    .s("name", &e.name)
                    .done(),
            );
        }
    }
    for sv in &s.lock.services {
        for e in &sv.methods {
            let l = Line::new("lock-method").s("service", &sv.node);
            out.push(l.s("name", &e.name).n("ordinal", e.ordinal).done());
        }
    }
}
