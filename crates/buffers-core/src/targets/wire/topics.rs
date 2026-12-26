//! Renders Kotlin constants for the topics a schema publishes.
//!
//! The binding between a topic name and the message carried on it appears
//! nowhere in the generated protobuf types, so subscribing otherwise means
//! retyping a string literal that nothing checks.

use super::Run;
use super::select::{allows, finish, first_line, join};
use crate::diag::go_quote;
use crate::emit::Buf;
use crate::gosort::sort_slice;
use crate::naming::screaming_snake;
use crate::options::Transport;

/// One topic constant.
struct Entry {
    /// The Kotlin constant name.
    constant: String,
    /// The topic name.
    topic: String,
    /// The message a subscriber decodes with.
    type_name: String,
    /// The method's first doc line.
    doc: String,
    /// The JVM package of the file declaring the service.
    package: String,
}

impl Run<'_> {
    /// Renders `Topics.kt` for the topic methods, when there are any.
    pub(super) fn topics(&mut self) {
        let mut entries = Vec::new();
        for f in &self.schema.files {
            for s in &f.services {
                if s.skip || !allows(&s.targets) {
                    continue;
                }
                for m in &s.methods {
                    if m.transport != Transport::Topic || m.skip || !allows(&m.targets) {
                        continue;
                    }
                    let out = m.output.as_deref().and_then(|n| self.schema.message(n));
                    entries.push(Entry {
                        constant: screaming_snake(&m.name),
                        topic: m.topic.clone(),
                        type_name: out
                            .map_or("Unit".into(), |o| format!("{}.{}", f.jvm_package, o.name)),
                        doc: first_line(&m.doc).to_string(),
                        package: f.jvm_package.clone(),
                    });
                }
            }
        }
        // gosort: Go's sort.Slice is not stable; two equal topics may swap there.
        sort_slice(&mut entries, |a, b| a.topic < b.topic);
        let Some(first) = entries.first() else { return };
        let pkg = first.package.clone();

        let mut b = Buf::new();
        b.raw(&self.banner("(every service in this run)"));
        b.line("");
        b.linef(format_args!("package {pkg}"));
        b.line("");
        for l in HEAD {
            b.line(l);
        }
        b.block("object Topics {", "}", |b| {
            for (i, e) in entries.iter().enumerate() {
                if i > 0 {
                    b.line("");
                }
                if e.doc.is_empty() {
                    b.linef(format_args!("/** Carries [{}]. */", e.type_name));
                } else {
                    b.linef(format_args!("/** {} Carries [{}]. */", e.doc, e.type_name));
                }
                b.linef(format_args!(
                    "const val {}: String = {}",
                    e.constant,
                    go_quote(&e.topic)
                ));
            }
        });
        self.sink(join(&pkg.replace('.', "/"), "Topics.kt"), finish(&b));
    }
}

/// The doc comment of the object.
const HEAD: [&str; 8] = [
    "/**",
    " * Topics published by the services in this schema.",
    " *",
    " * The binding between a topic name and the message carried on it exists nowhere",
    " * in the generated protobuf types, so subscribing otherwise means retyping a",
    " * string literal that nothing checks. [type] is the message a subscriber should",
    " * decode with.",
    " */",
];
