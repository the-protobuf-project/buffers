//! The text of one `.options` file.
//!
//! nanopb reads a line as a name, a space and options in protobuf text format; a
//! name with a slash is matched against the path of the .proto. A comment starts
//! with `#`.

use super::problem::lost_arm;
use super::{Output, Run};
use crate::emit::Buf;
use crate::graph::{File, Message};
use crate::provenance::{self, Comment};

impl Run<'_> {
    /// Writes the options of one file and collects what is wrong with its fields.
    pub(super) fn file(&mut self, f: &File) {
        let mut b = Buf::new();
        let mut info = self.info.clone();
        info.source = f.path.clone();
        b.raw(&provenance::render(Comment::Hash, &info));
        b.line("");
        let out = self.split_imports(f).1;
        if !out.is_empty() {
            let list: Vec<String> = out.iter().map(|p| format!("exclude:\"{p}\"")).collect();
            b.line("");
            b.line("# Imports that no field uses, so the header does not include theirs.");
            b.line(&format!("{} {}", f.path, list.join(" ")));
        }
        for (m, gone) in self.messages(f) {
            let lines = if gone {
                vec![format!("{} skip_message:true", m.node)]
            } else {
                self.message(m)
            };
            if !lines.is_empty() {
                b.line("");
                lines.iter().for_each(|l| b.line(l));
            }
        }
        let stem = f.path.strip_suffix(".proto").unwrap_or(&f.path);
        self.files.push(Output {
            path: format!("{stem}.options"),
            content: b.as_str().to_string(),
        });
    }

    /// The lines of one message: its fields that need an option, and a comment
    /// for each one nanopb cannot hold. A warning goes with it, unless nothing to
    /// generate uses the message.
    fn message(&mut self, m: &Message) -> Vec<String> {
        // The entry of a map is described by the map field.
        if m.is_map_entry {
            return Vec::new();
        }
        let warn = self.reached.contains(&m.node);
        let mut lines = Vec::new();
        for f in &m.fields {
            let shape = self.shape(m, f);
            if let Some(p) = &shape.problem {
                lines.push(format!("# {}: {}", f.node, p.note()));
                if warn {
                    self.diags.push(p.diagnostic(f));
                }
            }
            if !shape.options.is_empty() {
                lines.push(format!("{} {}", f.node, shape.options));
            }
            // An arm that is a callback itself is told so by its own problem.
            if warn && f.oneof.is_some() && shape.problem.is_none() && !self.left_out(m, f) {
                let lost = self.callback_in(&f.message);
                self.diags.extend(lost.map(|n| lost_arm(f, &n)));
            }
        }
        lines
    }
}
