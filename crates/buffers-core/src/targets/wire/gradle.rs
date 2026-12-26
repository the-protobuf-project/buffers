//! Renders the `wire { }` build block, whose interesting half is the
//! tree-shaking roots.
//!
//! Wire prunes everything unreachable from a declared root, and choosing those
//! by hand is tedious and goes stale. AIP makes the choice mechanical, with the
//! justification on every line.

use super::Run;
use super::select::finish;
use crate::diag::{Diagnostic, Rule, go_quote};
use crate::emit::Buf;
use std::collections::BTreeMap;

impl Run<'_> {
    /// Renders `wire.gradle.kts`.
    pub(super) fn gradle(&mut self) {
        let roots = self.roots();
        let pkgs = self.jvm_packages();

        let mut b = Buf::new();
        b.raw(&self.banner("(every file in this run)"));
        b.line("");
        for l in INTRO {
            b.line(l);
        }
        b.line("");
        b.block("wire {", "}", |b| {
            b.block("sourcePath {", "}", |b| {
                b.line(r#"srcDir("src/main/proto")"#)
            });
            b.line("");
            if !roots.is_empty() {
                for l in ROOTS_NOTE {
                    b.line(l);
                }
                b.block("roots(", ")", |b| {
                    // A trailing comma on the last entry is valid Kotlin and
                    // keeps a later addition to a one-line diff.
                    for (root, why) in &roots {
                        b.linef(format_args!("{}, // {why}", go_quote(root)));
                    }
                });
                b.line("");
            }
            language_block(b, self.lang);
        });
        if !pkgs.is_empty() {
            b.line("");
            for l in PACKAGES_NOTE {
                b.line(l);
            }
            for (proto, jvm) in &pkgs {
                b.linef(format_args!("//   {proto} -> {jvm}"));
            }
        }
        self.sink("wire.gradle.kts".into(), finish(&b));
    }

    /// Returns each proto package's JVM package, sorted by proto package,
    /// reporting one proto package that maps to two: Wire generates one package
    /// per proto package, so the last would silently win.
    fn jvm_packages(&mut self) -> BTreeMap<String, String> {
        let mut seen: BTreeMap<String, String> = BTreeMap::new();
        for f in &self.schema.files {
            let Some(first) = seen.get(&f.package) else {
                seen.insert(f.package.clone(), f.jvm_package.clone());
                continue;
            };
            if *first != f.jvm_package {
                self.diags.push(Diagnostic {
                    rule: Rule::Lint,
                    node: f.package.clone(),
                    message: format!(
                        "proto package {} maps to two JVM packages ({first} and {}); Wire generates one package per proto package and the last one wins",
                        f.package, f.jvm_package
                    ),
                    hint: "set the same (buffers.v1.file).jvm_package on every file of the package".into(),
                });
            }
        }
        seen
    }
}

/// The block of the language the run is written for.
fn language_block(b: &mut Buf, lang: &str) {
    match lang {
        "kotlin" => b.block("kotlin {", "}", |b| {
            b.line("// suspending is the call style for a coroutine codebase; use");
            b.line("// \"blocking\" if the callers are not suspend functions.");
            b.line(r#"rpcCallStyle = "suspending""#);
            b.line(r#"rpcRole = "client""#);
            b.line("javaInterop = false");
        }),
        "java" => b.block("java {", "}", |b| b.line("android = false")),
        "swift" => b.block("swift {", "}", |_| {}),
        _ => {}
    }
}

/// What the file says about itself, before the block.
const INTRO: [&str; 11] = [
    "// This is a fragment, not a build file: paste the block below into your",
    "// build.gradle.kts, or keep it here and read it as the record of which types",
    "// are API roots.",
    "//",
    "// It is not written as an `apply(from = ...)` script because the Kotlin DSL",
    "// cannot configure a typed plugin extension from an applied script without",
    "// resolving the plugin's types by hand, which is worse to read than a paste.",
    "//",
    "// Wire consumes the .proto files directly. There is no generated schema to",
    "// point at, and `sourcePath` below should name wherever your protos already",
    "// live.",
];

/// Why the roots are derived.
const ROOTS_NOTE: [&str; 7] = [
    "// Tree-shaking roots, derived from AIP rather than chosen by hand.",
    "//",
    "// An API's reachable surface is exactly its services plus its resources:",
    "// everything a caller can invoke hangs off a method, and everything a",
    "// resource carries hangs off the resource. Wire closes over these",
    "// transitively and prunes the rest, so a JVM app stops paying for",
    "// messages it never touches.",
];

/// Why the JVM packages are listed.
const PACKAGES_NOTE: [&str; 4] = [
    "// JVM packages the generated code will land in, one per proto package.",
    "// Taken from (buffers.v1.file).jvm_package, then java_package, then the proto",
    "// package — the same order Wire itself resolves them in, recorded here so a",
    "// reviewer can see the result without running the build.",
];
