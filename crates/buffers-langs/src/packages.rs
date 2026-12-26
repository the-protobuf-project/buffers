//! Computes the per-invocation flags that make generated code declare the package
//! the proto asked for, and reports the cases where it cannot.
//!
//! Both toolchains derive a package from the schema rather than from the proto,
//! so left alone they emit `package sensors.v1` where protoc would have written
//! `package com.sensors.v1`. The flags here correct that where a flag exists, and
//! where none does the caller is told rather than left to discover it.

use crate::capability::flatc_supports_go_module;
use crate::layout::{Group, Nesting, nesting_of};

/// Computes the options a compiler takes attached to the generator name rather
/// than as flags. Only Thrift has any, and only for Go, where it solves the
/// problem of `--go-module-name`: the generator knows the package tree and not
/// the module root, so it writes a cross-package import as a bare path.
/// `package_prefix` is prepended to every generated import and has to end in a
/// slash, because thrift concatenates it rather than joining it.
pub(crate) fn generator_options(target: &str, lang: &str, g: &Group) -> Vec<String> {
    if target != "thrift" || lang != "go" || g.go_module.is_empty() {
        return Vec::new();
    }
    let module = g.go_module.strip_suffix('/').unwrap_or(&g.go_module);
    vec![format!("package_prefix={module}/")]
}

/// Computes the per-group flags that make the generated package match what the
/// proto declares. capnp derives its packages from the annotations already in the
/// schema, so there is nothing to pass for it.
pub(crate) fn package_flags(target: &str, lang: &str, g: &Group) -> Vec<String> {
    if target != "flatbuffers" {
        return Vec::new();
    }
    match lang {
        "java" => match jvm_prefix(&g.jvm_package, &g.namespace) {
            Some(prefix) => vec!["--java-package-prefix".to_string(), prefix],
            None => Vec::new(),
        },
        // Kotlin gets deliberately no flag: --java-package-prefix is Java-only,
        // flatc accepts it alongside --kotlin and ignores it, and passing it would
        // look like the package was honoured while it was not.
        "go" => {
            let mut flags = Vec::new();
            if !g.go_package.is_empty() {
                flags.extend(["--go-namespace".to_string(), g.go_package.clone()]);
            }
            // Only when the installed flatc knows the flag: an older one rejects
            // it outright, which turns a degraded result into a failed run.
            if !g.go_module.is_empty() && flatc_supports_go_module() {
                flags.extend(["--go-module-name".to_string(), g.go_module.clone()]);
            }
            flags
        }
        _ => Vec::new(),
    }
}

/// Keeps a generated file's cross-file references resolvable once the output has
/// been spread across directories. flatc writes bare include statements
/// (`#include "wellknown_generated.h"`) that resolve only while every file sits
/// in one directory; `--keep-prefix` carries the schema's own include path
/// through. It applies only where output was spread out: a generator that nests by
/// namespace resolves its own imports.
pub(crate) fn include_flags(target: &str, lang: &str) -> Vec<String> {
    // flatcc has no --keep-prefix: it names an include by the base name of the
    // schema, and writes the included schema's headers beside the includer's.
    if target != "flatbuffers" || lang == "c" || nesting_of(target, lang) != Nesting::NestFlat {
        return Vec::new();
    }
    vec!["--keep-prefix".to_string()]
}

/// Recovers the prefix that turns the schema namespace into the proto's
/// java_package. flatc has only `--java-package-prefix`, prepended to the
/// namespace it derived, so `namespace sensors.v1` with java_package
/// `com.sensors.v1` needs the prefix `com`. When java_package does not end with
/// the namespace the two cannot be reconciled this way.
pub(crate) fn jvm_prefix(jvm_package: &str, namespace: &str) -> Option<String> {
    if jvm_package.is_empty() || namespace.is_empty() || jvm_package == namespace {
        return None;
    }
    let prefix = jvm_package.strip_suffix(&format!(".{namespace}"))?;
    (!prefix.is_empty()).then(|| prefix.to_string())
}

/// Reports whether a java_package can be expressed as a flatc package prefix over
/// the given namespace, so a caller can warn once rather than silently emitting
/// the wrong package.
pub fn jvm_package_reconcilable(jvm_package: &str, namespace: &str) -> bool {
    if jvm_package.is_empty() || jvm_package == namespace {
        return true; // nothing to reconcile
    }
    jvm_prefix(jvm_package, namespace).is_some()
}

/// Reports whether flatc will emit the proto's java_package for Kotlin output. It
/// will not unless java_package already equals the namespace: flatc has no Kotlin
/// package option, and the Java one does not apply.
pub fn kotlin_honours_jvm_package(jvm_package: &str, namespace: &str) -> bool {
    jvm_package.is_empty() || jvm_package == namespace
}

// Why --gen-onefile is not used, though it would give Go idiomatic file names:
// flatc names one file per generated type, where Go convention is one lowercase
// file per source schema, and --gen-onefile produces exactly that. It emits Go
// that does not compile: the file carries a fixed import block (flatbuffers and
// strconv) whatever the schema contains, and Go treats an unused import as an
// error, so any schema that is not both table-bearing and enum-bearing breaks.
// The worse file names with code that builds is the right way round.
