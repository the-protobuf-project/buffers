//! Finds the compilers and lays rendered files out on disk.

use crate::harness::Tree;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

/// Whether a missing toolchain fails a test instead of skipping it.
pub fn required() -> bool {
    std::env::var("BUFFERS_REQUIRE_TOOLCHAINS").is_ok_and(|v| v == "1")
}

/// Finds a compiler on PATH. A missing one fails the test when
/// BUFFERS_REQUIRE_TOOLCHAINS=1 and otherwise prints one line and returns None.
pub fn require_tool(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    if let Some(found) = std::env::split_paths(&path)
        .map(|d| d.join(name))
        .find(|p| p.is_file())
    {
        return Some(found);
    }
    skip_toolchain(&format!("{name} is not on PATH"));
    None
}

/// Reports a toolchain that is there but cannot do the check: one line, or a
/// failure under BUFFERS_REQUIRE_TOOLCHAINS=1.
pub fn skip_toolchain(reason: &str) {
    assert!(!required(), "{reason} and BUFFERS_REQUIRE_TOOLCHAINS=1");
    println!("skipped: {reason}");
}

/// Writes rendered files into a fresh temp directory, since a compiler needs real
/// files to resolve includes against.
pub fn write_tree(files: &Tree) -> TempDir {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    for (rel, body) in files {
        let full = dir.path().join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent)
                .unwrap_or_else(|e| panic!("create {}: {e}", parent.display()));
        }
        fs::write(&full, body).unwrap_or_else(|e| panic!("write {}: {e}", full.display()));
    }
    dir
}

/// Lists the files of `dir` with the extension, relative and sorted. None is a
/// failure.
pub fn schema_files(dir: &Path, ext: &str) -> Vec<String> {
    let mut out: Vec<String> = crate::harness::read_tree(dir)
        .into_keys()
        .filter(|p| p.ends_with(ext))
        .collect();
    out.sort();
    assert!(!out.is_empty(), "no {ext} files were generated");
    out
}

/// Cuts compiler output to its first `n` lines.
pub fn first_lines(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.splitn(n + 1, '\n').collect();
    if lines.len() > n {
        let mut kept = lines[..n].to_vec();
        kept.push("... (truncated)");
        return kept.join("\n");
    }
    lines.join("\n")
}

/// Runs a command in `dir` and returns its output, standard output then standard
/// error, when it fails.
pub fn run_in(dir: &Path, mut cmd: Command) -> Result<(), String> {
    let out = cmd
        .current_dir(dir)
        .output()
        .map_err(|e| format!("{:?}: {e}", cmd.get_program()))?;
    if out.status.success() {
        return Ok(());
    }
    Err(format!(
        "{:?}: exit {:?}\n{}{}",
        cmd.get_program(),
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    ))
}

/// Whether Cap'n Proto's own schema files are on its standard import path.
/// Every emitted .capnp imports /capnp/c++.capnp, and some packagings install the
/// compiler without it. Without them the test is skipped, or fails when the
/// toolchains are required.
pub fn capnp_schemas_present() -> bool {
    let found = [
        "/usr/include",
        "/usr/local/include",
        "/opt/homebrew/include",
    ]
    .iter()
    .any(|d| Path::new(d).join("capnp/c++.capnp").is_file());
    if !found {
        skip_toolchain("capnp is installed but capnp/c++.capnp is not on its import path");
    }
    found
}
