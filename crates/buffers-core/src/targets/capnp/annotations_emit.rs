//! The values the annotation blocks carry, derived from the proto's own
//! options, and the two warnings about generators that cannot take the schema.
//!
//! `$Go.import` means what go_package already means and `$Java.package` what
//! java_package does, so neither is re-declared in buffers.v1: asking an author
//! to restate a path in a second vocabulary is how the two come to disagree.

use super::run::Run;
use super::select::capnp_path;
use crate::diag::{Diagnostic, Rule};
use crate::gopath;
use crate::graph::{File, Service};

/// The proto option a language's annotation is derived from, so the diagnostic
/// points at the fix rather than at the symptom.
pub(super) fn missing_option(lang: &str) -> String {
    match lang {
        "go" => "go_package".to_string(),
        "java" => "java_package (or (buffers.v1.file).jvm_package)".to_string(),
        _ => format!("{lang} package"),
    }
}

/// The Go import path of a generated capnp file: the module root joined to the
/// schema file's directory, since that is where capnpc-go writes it.
pub(super) fn go_import_path(module: &str, schema_path: &str) -> String {
    let dir = gopath::dir(&capnp_path(schema_path));
    if dir == "." || dir == "/" {
        return module.to_string();
    }
    format!("{module}/{dir}")
}

/// capnproto-java's outer class name: the base name of the proto, PascalCased,
/// with `Capnp` appended.
pub(super) fn outer_classname(proto_path: &str) -> String {
    let base = proto_path.rsplit('/').next().unwrap_or(proto_path);
    let base = base.strip_suffix(".proto").unwrap_or(base);
    let mut out = String::new();
    for part in base.split('_').filter(|p| !p.is_empty()) {
        let mut chars = part.chars();
        if let Some(c) = chars.next() {
            out.push(c.to_ascii_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out + "Capnp"
}

/// Folds the spellings a caller might use onto the language keys: `c++` and
/// `cpp` are one generator, `kotlin` is produced by the Java one.
pub(super) fn normalize_lang(lang: &str) -> String {
    let lower = lang.to_lowercase();
    match lower.as_str() {
        "cpp" | "c++" => "c++".to_string(),
        "kotlin" | "kt" | "java" => "java".to_string(),
        "golang" | "go" => "go".to_string(),
        "typescript" | "ts" => "ts".to_string(),
        _ => lower,
    }
}

impl Run<'_> {
    /// Whether a file references a type declared elsewhere, the only case where
    /// a missing `$Go.import` breaks the build.
    pub fn cross_file(&self, f: &File) -> bool {
        f.imports.iter().any(|i| !i.starts_with("google/protobuf/")) || !self.file_needs.is_empty()
    }

    /// Reports a file that will hit a known capnpc-go defect: for an enum it
    /// emits `capnp.EnumList` but adds the `capnp` import only when the file
    /// also holds a struct or an interface, so an enum-only file generates Go
    /// that does not compile. Not this plugin's to correct, but worth saying.
    pub fn warn_enum_only_go(&mut self, f: &File, msgs: usize, enums: usize, svcs: usize) {
        if !self.annotations.contains("go") || enums == 0 || msgs > 0 || svcs > 0 {
            return;
        }
        self.diags.push(Diagnostic {
            rule: Rule::Lint,
            node: f.path.clone(),
            message: format!(
                "{} declares only enums, and capnpc-go emits capnp.EnumList without the matching import for such a file — the generated Go will not compile (undefined: capnp)",
                f.path
            ),
            hint: "an upstream capnpc-go defect, not a problem with this schema; move one message into the file, or generate this file's Go with a patched capnpc-go".to_string(),
        });
    }

    /// Reports a schema Java cannot be generated from: capnproto-java
    /// implements serialization only, and aborts on an interface with
    /// `failed: interfaces not implemented`. Kotlin is a Java run.
    pub fn warn_interfaces_for_java(&mut self, f: &File, svcs: &[&Service]) {
        if !self.annotations.contains("java") || svcs.is_empty() {
            return;
        }
        let names: Vec<&str> = svcs.iter().map(|s| s.name.as_str()).collect();
        self.diags.push(Diagnostic {
            rule: Rule::Target,
            node: f.path.clone(),
            message: format!(
                "{} emits interfaces for {}, and capnproto-java implements serialization only — capnpc-java aborts on an interface with \"failed: interfaces not implemented\" rather than reporting it",
                f.path,
                names.join(", ")
            ),
            hint: "keep the services out of the Java build with (buffers.v1.service).targets, or take Java from the FlatBuffers or Thrift target, both of which generate a service surface".to_string(),
        });
    }
}
