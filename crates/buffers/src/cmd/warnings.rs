//! Reports of a degraded result the run is going to produce anyway.
//!
//! Each exists because the toolchain's own symptom appears far from its cause: a
//! Kotlin package that differs from the Java one, generated Go that fails with
//! "not in std", a TypeScript import that resolves to nothing. None of them stop
//! the run.

use crate::config::Entry;
use buffers_core::diag::go_quote as q;
use buffers_langs::{self as langs, Group};
use std::io::Write;

/// Reports a java_package flatc cannot be made to emit, and a Kotlin output that
/// will not share the Java package.
pub fn warn_unreconcilable_jvm(err: &mut dyn Write, groups: &[Group], languages: &[String]) {
    let java = languages.iter().any(|l| l == "java");
    let kotlin = languages.iter().any(|l| l == "kotlin" || l == "kotlin-kmp");
    for g in groups {
        if java && !langs::jvm_package_reconcilable(&g.jvm_package, &g.namespace) {
            let _ = write!(
                err,
                "warning: {} declares java_package {}, which flatc cannot emit over namespace {} \
— it supports only a prefix prepended to the namespace, and {} is not one. \
The generated package will be {}.\n    fix: make java_package end with the proto package, or set \
(buffers.v1.file).namespace to match\n",
                g.dir,
                q(&g.jvm_package),
                q(&g.namespace),
                q(&g.jvm_package),
                q(&g.namespace)
            );
        }
        if kotlin && !langs::kotlin_honours_jvm_package(&g.jvm_package, &g.namespace) {
            let _ = write!(
                err,
                "warning: {} declares java_package {}, but flatc has no Kotlin package option \
— the Java one does not apply — so the Kotlin output will declare {}. \
Java and Kotlin generated from this schema will not share a package.\n    fix: set \
(buffers.v1.file).namespace to {} if the two must agree\n",
                g.dir,
                q(&g.jvm_package),
                q(&g.namespace),
                q(&g.jvm_package)
            );
        }
    }
}

/// Reports a flatc too old to make generated Go compile.
pub fn warn_old_flatc_for_go(err: &mut dyn Write, e: &Entry, languages: &[String]) {
    if e.target != "flatbuffers" || langs::flatc_supports_go_module() {
        return;
    }
    if languages.iter().any(|l| l == "go") {
        let _ = writeln!(err, "warning: {}", langs::GO_MODULE_FLAG_HINT);
    }
}

/// Reports Cap'n Proto TypeScript output whose imports will not resolve.
pub fn warn_capnp_typescript(
    err: &mut dyn Write,
    e: &Entry,
    groups: &[Group],
    languages: &[String],
) {
    for l in languages {
        if !langs::capnp_typescript_nested_imports(&e.target, l, groups) {
            continue;
        }
        let _ = write!(
            err,
            "warning: capnp {l} output is emitted into a nested tree, and both TypeScript \
generators write cross-file imports relative to the schema root rather than to \
the generated file — every file below the root will import a path that does not \
exist (error TS2307).\n    fix: {}\n",
            langs::capnp_typescript_hint()
        );
        return;
    }
}
