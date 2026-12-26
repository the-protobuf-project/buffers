//! The file footer: the root type, identifier and extension that make a .fbs
//! readable as a self-describing payload.

use super::run::Run;
use crate::diag::{Diagnostic, Rule, go_quote};
use crate::emit::Buf;
use crate::graph::{File, Message};

impl Run<'_> {
    /// Emits root_type, file_identifier and file_extension, in the order flatc
    /// requires them, or the diagnostic when the file's roots cannot be honoured.
    pub fn file_footer(&mut self, b: &mut Buf, f: &File, msgs: &[&Message]) {
        let roots: Vec<&&Message> = msgs.iter().filter(|m| m.fbs_root).collect();
        let node = f.path.clone();
        if roots.len() > 1 {
            let names: Vec<&str> = roots.iter().map(|m| m.name.as_str()).collect();
            self.collect(Some(Diagnostic {
                rule: Rule::Target,
                node,
                message: format!(
                    "{} messages set (buffers.v1.message).fbs_root ({}); a .fbs has one root_type",
                    roots.len(),
                    names.join(", ")
                ),
                hint: "keep fbs_root on the message that is actually the payload and remove it from the others".into(),
            }));
            return;
        }
        let Some(root) = roots.first() else {
            if !f.identifier.is_empty() {
                self.collect(Some(Diagnostic {
                    rule: Rule::Target,
                    node,
                    message: "file_id is set but no message sets (buffers.v1.message).fbs_root; flatc rejects a file_identifier without a root_type".into(),
                    hint: "mark the payload message with fbs_root, or clear file_id".into(),
                }));
            }
            return;
        };
        b.line("");
        b.linef(format_args!("root_type {};", root.name));
        if !f.identifier.is_empty() {
            b.linef(format_args!("file_identifier {};", go_quote(&f.identifier)));
        }
        if !f.extension.is_empty() {
            b.linef(format_args!("file_extension {};", go_quote(&f.extension)));
        }
    }
}
