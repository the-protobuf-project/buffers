//! The per-language annotation blocks: which languages need one, what each
//! carries, and the file-level lines written into a header.
//!
//! The block cannot always be emitted, because its `using` import is
//! unresolvable for anyone not compiling that language. So the set is chosen
//! per run, from the languages actually being produced. Rust, C++ and
//! TypeScript need none: their generators derive everything from the path and
//! the schema, and `$Cxx.namespace` is emitted unconditionally.

use super::annotations_emit::{go_import_path, missing_option, normalize_lang, outer_classname};
use super::run::Run;
use crate::diag::{Diagnostic, Rule, go_quote};
use crate::emit::Buf;
use crate::graph::File;
use std::collections::BTreeSet;

/// The languages whose generators need annotation blocks, sorted.
pub fn annotation_languages() -> Vec<String> {
    vec!["go".to_string(), "java".to_string()]
}

/// Whether a language's generator requires annotations.
pub fn needs_annotations(lang: &str) -> bool {
    spec(&normalize_lang(lang)).is_some()
}

/// The `using` name and the import path of a language's annotation schema.
/// The path is absolute in capnp terms, resolved against the import path.
fn spec(lang: &str) -> Option<(&'static str, &'static str)> {
    match lang {
        "go" => Some(("Go", "/go.capnp")),
        "java" => Some(("Java", "/capnp/java.capnp")),
        _ => None,
    }
}

/// The normalized set of languages a run emits annotations for. The requested
/// language is folded in with the explicit set, so a caller who only says
/// `go` gets a schema Go can compile.
pub(super) fn annotation_set(configured: &[String], lang: &str) -> BTreeSet<String> {
    configured
        .iter()
        .map(String::as_str)
        .chain([lang])
        .map(normalize_lang)
        .filter(|n| spec(n).is_some())
        .collect()
}

impl Run<'_> {
    /// Renders the `using` and annotation lines for one file, for every
    /// language this run was told to support.
    pub fn annotation_header(&mut self, b: &mut Buf, f: &File) {
        let langs: Vec<String> = self.annotations.iter().cloned().collect();
        for lang in langs {
            let Some((alias, import)) = spec(&lang) else {
                continue;
            };
            let Some(lines) = self.render_lang(&lang, f) else {
                // The file lacks what the language needs. The `using` alone would
                // add an unresolvable import for no benefit, so say so instead.
                let missing = missing_option(&lang);
                self.diags.push(Diagnostic {
                    rule: Rule::Target,
                    node: f.path.clone(),
                    message: format!(
                        "capnp {lang} output was requested, but {} declares no {missing}; the generator will reject the emitted schema",
                        f.path
                    ),
                    hint: format!("add `option {missing}` to the .proto"),
                });
                continue;
            };
            b.linef(format_args!("using {alias} = import {};", go_quote(import)));
            for line in lines {
                b.line(&line);
            }
        }
    }

    /// The file-level lines of one language, or None when the file lacks what
    /// the language needs.
    fn render_lang(&mut self, lang: &str, f: &File) -> Option<Vec<String>> {
        match lang {
            "go" => self.render_go(f),
            "java" => {
                if f.jvm_package.is_empty() {
                    return None;
                }
                Some(vec![
                    format!("$Java.package({});", go_quote(&f.jvm_package)),
                    // capnproto-java puts every type in one outer class and needs
                    // its name, derived as protoc does for java_outer_classname.
                    format!(
                        "$Java.outerClassname({});",
                        go_quote(&outer_classname(&f.path))
                    ),
                ])
            }
            _ => None,
        }
    }

    /// The Go lines. `$Go.import` must name where the generated file ends up,
    /// which mirrors the schema tree, not the proto's go_package. The module
    /// root is configuration; without it the import is omitted, and reported
    /// when a file references another.
    fn render_go(&mut self, f: &File) -> Option<Vec<String>> {
        if f.go_package.is_empty() {
            return None;
        }
        let mut lines = vec![format!("$Go.package({});", go_quote(&f.go_package))];
        if !self.go_module.is_empty() {
            let path = go_import_path(self.go_module, &f.path);
            lines.push(format!("$Go.import({});", go_quote(&path)));
        } else if self.cross_file(f) {
            self.diags.push(Diagnostic {
                rule: Rule::Target,
                node: f.path.clone(),
                message: format!(
                    "{} references types in another file, and capnp Go output was requested without go_module; capnpc-go will emit an import path it cannot resolve",
                    f.path
                ),
                hint: "set go_module to the Go module the generated capnp code will live in (the go_module opt, or go_module: in buffers.yaml)".to_string(),
            });
        }
        Some(lines)
    }
}
