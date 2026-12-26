//! Locates the annotation schemas some capnp generators require.
//!
//! A schema emitting `using Go = import "/go.capnp";` does not compile, in any
//! language, unless go.capnp is on the import path. That file ships inside the
//! capnpc-go Go module rather than on the system include path, so it is found,
//! not assumed. Without it `capnp compile -o c++` fails with "file not found:
//! /go.capnp" on a schema that has nothing to do with Go.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::gopath::{dir, join};

/// Returns a directory to add to capnp's import path for the given language's
/// annotation schema, if one was found. A miss is not an error: capnp produces
/// its own diagnostic, which names the missing import.
pub(crate) fn annotation_import_path(lang: &str) -> Option<String> {
    match lang {
        "go" => go_capnp_dir(),
        // Cap'n Proto has no Kotlin generator; Kotlin consumes capnproto-java's
        // output, so a Kotlin run compiles the schema as Java and needs
        // capnp/java.capnp resolvable exactly as a Java run does.
        "java" | "kotlin" => java_capnp_dir(),
        _ => None,
    }
}

/// Finds the directory holding go.capnp, at std/go.capnp inside the capnpc-go
/// module. The cache path carries a version, so it is globbed. v3 comes first,
/// the current major; v2 is a fallback because the v3 module still pulls it in.
fn go_capnp_dir() -> Option<String> {
    let cache = go_env("GOMODCACHE");
    if cache.is_empty() {
        return None;
    }
    let v3 = (join(&cache, "capnproto.org/go/capnp"), "v3@");
    let v2 = (join(&cache, "capnproto.org/go"), "capnp@");
    for (parent, prefix) in [v3, v2] {
        let mut matches = glob_versions(&parent, prefix);
        // Several versions may be cached; the greatest of them is the highest.
        matches.sort();
        if let Some(best) = matches.pop() {
            return Some(dir(&best));
        }
    }
    None
}

/// Lists `parent/<prefix>*/std/go.capnp` files that exist.
fn glob_versions(parent: &str, prefix: &str) -> Vec<String> {
    let Ok(read) = fs::read_dir(parent) else {
        return Vec::new();
    };
    read.flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| name.starts_with(prefix))
        .map(|name| join(&join(parent, &name), "std/go.capnp"))
        .filter(|p| fs::symlink_metadata(p).is_ok())
        .collect()
}

/// Finds the directory holding capnp/java.capnp, which capnproto-java installs
/// under a prefix's include/. The usual prefixes are checked directly.
fn java_capnp_dir() -> Option<String> {
    let mut candidates = Vec::new();
    if let Some(prefix) = std::env::var("CAPNP_JAVA_PREFIX")
        .ok()
        .filter(|p| !p.is_empty())
    {
        candidates.push(join(&prefix, "include"));
    }
    candidates.extend(
        [
            "/usr/local/include",
            "/usr/include",
            "/opt/homebrew/include",
        ]
        .map(String::from),
    );
    candidates
        .into_iter()
        .find(|d| Path::new(&join(d, "capnp/java.capnp")).exists())
}

/// Reads one `go env` value, returning "" when the Go toolchain is absent.
fn go_env(name: &str) -> String {
    match Command::new("go").args(["env", name]).output() {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        _ => String::new(),
    }
}
