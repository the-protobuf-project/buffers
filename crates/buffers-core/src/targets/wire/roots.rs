//! The tree-shaking roots: an API's services plus its resources, each with the
//! reason it is one.
//!
//! The reason is emitted as a trailing comment. A roots list without them is a
//! wall of fully qualified names that nobody can review; with them, a stale
//! entry is visible as a line whose justification no longer holds.

use super::Run;
use super::select::allows;
use crate::diag::go_quote;
use crate::options::Transport;
use std::collections::BTreeMap;

impl Run<'_> {
    /// Derives the roots and, for each, the reason, sorted by name.
    pub(super) fn roots(&self) -> BTreeMap<String, String> {
        let mut why: BTreeMap<String, String> = BTreeMap::new();
        for f in &self.schema.files {
            for s in &f.services {
                if s.skip || !allows(&s.targets) {
                    continue;
                }
                why.insert(format!("{}.{}", s.package, s.name), "service".into());

                // A topic payload is reachable from its method, so rooting it is
                // redundant for tree shaking, but a publication is part of the
                // API surface a reviewer scanning this list should see.
                for m in &s.methods {
                    if m.transport != Transport::Topic {
                        continue;
                    }
                    if let Some(out) = &m.output {
                        let reason = format!("payload of topic {}", go_quote(&m.topic));
                        why.insert(out.clone(), reason);
                    }
                }
            }
            for m in self.flatten_messages(f) {
                let Some(res) = &m.resource else { continue };
                why.entry(m.node.clone())
                    .or_insert_with(|| format!("AIP-123 resource {}", res.type_));
            }
        }
        why
    }
}
