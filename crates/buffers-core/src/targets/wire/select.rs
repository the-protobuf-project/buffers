//! What the target emits: which declarations survive the skip and target
//! filters, and the small helpers the files share.

use super::Run;
use crate::emit::Buf;
use crate::graph::{File, Message, Schema, allows as admits};
use crate::provenance::{self, Comment};

/// Whether a target allow-list admits Wire; an empty list admits everything.
pub(super) fn allows(list: &[String]) -> bool {
    admits(list, "wire")
}

/// Adds the messages of `names` and what they nest, in declaration order. A
/// skipped message still has its nested ones visited.
fn walk<'a>(schema: &'a Schema, names: &[String], out: &mut Vec<&'a Message>) {
    for m in names.iter().filter_map(|n| schema.message(n)) {
        if !m.skip && !m.is_map_entry && allows(&m.targets) {
            out.push(m);
        }
        walk(schema, &m.nested, out);
    }
}

/// A doc comment's first line, for a one-line summary.
pub(super) fn first_line(doc: &str) -> &str {
    doc.split('\n').next().unwrap_or(doc)
}

/// The text of a finished buffer with exactly one newline at the end.
pub(super) fn finish(b: &Buf) -> String {
    let mut s = b.as_str().trim_end_matches('\n').to_owned();
    s.push('\n');
    s
}

/// Go's `path.Join` of a directory and a file name: joined with a slash and
/// cleaned, an empty directory dropped.
pub(super) fn join(dir: &str, name: &str) -> String {
    let joined = if dir.is_empty() {
        name.to_owned()
    } else {
        format!("{dir}/{name}")
    };
    let rooted = joined.starts_with('/');
    let mut out: Vec<&str> = Vec::new();
    for seg in joined.split('/') {
        match seg {
            "" | "." => {}
            ".." if matches!(out.last(), Some(&l) if l != "..") => {
                out.pop();
            }
            ".." if rooted => {}
            s => out.push(s),
        }
    }
    let text = out.join("/");
    match (rooted, text.is_empty()) {
        (true, _) => format!("/{text}"),
        (false, true) => ".".into(),
        (false, false) => text,
    }
}

impl<'a> Run<'a> {
    /// Every message a file declares, nested ones included.
    pub(super) fn flatten_messages(&self, f: &File) -> Vec<&'a Message> {
        let mut out = Vec::new();
        walk(self.schema, &f.messages, &mut out);
        out
    }

    /// The file header, naming the source the schema came from, not the output
    /// path: a reader who finds a surprising line needs to know what to edit.
    pub(super) fn banner(&self, source: &str) -> String {
        let mut info = self.info.clone();
        info.source = source.to_string();
        provenance::render(Comment::Slash, &info)
    }
}
