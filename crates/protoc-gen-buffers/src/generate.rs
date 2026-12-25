//! The example generator: for each proto to generate it writes a text file
//! that lists its messages and methods, with what kiln knows of them. The
//! parameter comments=true adds the comments. Replace it with your own.

use kiln_abi::factsv1::{Name, Node};
use kiln_abi::header::{self, Info};
use kiln_abi::irv1;
use kiln_abi::plugin::{Gen, GenResult};
use std::collections::HashMap;
use std::fmt::Write;

/// Writes a text file for each proto to generate.
pub fn generate(g: &Gen) -> GenResult {
    let with_comments = g.params().get("comments").is_some_and(|v| v == "true");
    for fd in g.files_to_generate() {
        // ir_file and facts_file decode this file alone, not the files it
        // imports; g.ir() and g.facts() decode every file.
        let f = g
            .ir_file(fd.name())?
            .ok_or_else(|| format!("kiln sent no graph of {}", fd.name()))?;
        let index = g.facts_file(fd.name())?.index();
        let name = &f.node.name;
        let info = Info {
            plugin_version: crate::VERSION.into(),
            compiler: g.compiler(),
            source: name.clone(),
            ..Info::default()
        };
        let mut out = header::render("#", &info);
        write!(
            out,
            "\n\n{name}: package {}, {}",
            f.package,
            g.edition(name).as_str_name()
        )?;
        for m in &f.messages {
            message(&mut out, m, with_comments)?;
        }
        for s in &f.services {
            for m in &s.methods {
                method(&mut out, m, &index, name)?;
            }
        }
        out.push('\n');
        g.write(
            format!("{}.txt", name.strip_suffix(".proto").unwrap_or(name)),
            out,
        );
    }
    Ok(())
}

/// Writes a message and its fields.
fn message(out: &mut String, m: &irv1::Message, with_comments: bool) -> std::fmt::Result {
    write!(out, "\n\nmessage {}", m.node.name)?;
    if let Some(r) = &m.resource {
        write!(out, ", resource {}", r.node.name)?;
    }
    if with_comments && !m.node.comment.is_empty() {
        for line in m.node.comment.trim().split('\n') {
            write!(out, "\n  # {line}")?;
        }
    }
    for f in &m.fields {
        let typ = if f.type_name.is_empty() {
            &f.type_
        } else {
            &f.type_name
        };
        let short = f.node.name.rsplit('.').next().unwrap_or_default();
        write!(out, "\n  {} {typ} {short} = {}", f.cardinality, f.number)?;
        if !f.behavior.is_empty() {
            write!(out, " ({})", f.behavior.join(", "))?;
        }
    }
    Ok(())
}

/// Writes a method. Its class, such as "get", and whether it only reads are
/// facts that kiln works out from the AIP rules.
fn method(
    out: &mut String,
    m: &irv1::Method,
    index: &HashMap<Name, &Node>,
    file: &str,
) -> std::fmt::Result {
    write!(out, "\n\nmethod {}", m.node.name)?;
    let Some(node) = index.get(&Name::new("method", m.node.name.as_str(), file)) else {
        return Ok(());
    };
    let class: String = node
        .facts
        .get("aip.method_class")
        .and_then(|f| f.decode().ok())
        .unwrap_or_default();
    if !class.is_empty() {
        write!(out, ", {class}")?;
    }
    if node
        .facts
        .get("aip.read_only")
        .and_then(|f| f.decode().ok())
        .unwrap_or(false)
    {
        write!(out, ", read only")?;
    }
    Ok(())
}
