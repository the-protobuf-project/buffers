//! The cost of Thrift having one flat scope per file: `p.FooBar` and
//! `p.Foo.Bar` both fold onto `FooBar`. It is reported, not resolved, because
//! renaming one would have to pick a loser.

use super::names::type_name;
use super::run::Run;
use super::select::{emittable_services, flatten_enums, flatten_messages, live_oneofs};
use super::union::union_type_name;
use crate::diag::{Diagnostic, Rule, go_quote};
use crate::graph::File;
use std::collections::BTreeMap;

impl Run<'_> {
    /// Reports two declarations that flatten onto one Thrift name.
    pub(super) fn report_collisions(&mut self, f: &File) {
        let s = self.schema;
        let mut by_name: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut add = |name: String, node: String| by_name.entry(name).or_default().push(node);

        for m in flatten_messages(s, f) {
            add(type_name(&m.node, &m.package), m.node.clone());
            for one in live_oneofs(m) {
                add(
                    union_type_name(m, one),
                    format!("{}.{} (union)", m.node, one.name),
                );
            }
        }
        for e in flatten_enums(s, f) {
            add(type_name(&e.node, &e.package), e.node.clone());
        }
        for svc in emittable_services(f) {
            add(type_name(&svc.node, &svc.package), svc.node.clone());
        }

        for (name, mut nodes) in by_name.into_iter().filter(|(_, n)| n.len() > 1) {
            nodes.sort();
            self.diags.push(Diagnostic {
                rule: Rule::Target,
                node: nodes[0].clone(),
                message: format!(
                    "{} all render as Thrift {}; Thrift has one flat scope per file, so a \
                     nested type folds its path into its name and these collide",
                    nodes.join(", "),
                    go_quote(&name)
                ),
                hint: "rename one of them in the .proto \u{2014} nothing here can choose, because renaming the \
                       loser would change a name consumers already compile against"
                    .to_string(),
            });
        }
    }
}
