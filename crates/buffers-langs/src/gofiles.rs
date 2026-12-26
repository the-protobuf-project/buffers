//! Renames flatc's PascalCase Go files to snake_case.

use crate::error::{Error, path_err};
use crate::gopath::{ext, join, split, walk};
use buffers_core::naming::go_file_name;
use std::collections::{HashMap, HashSet};
use std::fs;

/// Is appended to a name whose trailing word would otherwise be read as a build
/// constraint: SensorTest becomes sensor_test_fbs.go. "fbs" rather than something
/// generic, so a reader who finds the odd name can tell which generator produced
/// it.
const GO_FILE_GUARD: &str = "fbs";

/// A file waiting for its new name.
struct Pending {
    path: String,
    dir: String,
    base: String,
}

/// Rewrites PascalCase .go file names under a directory to snake_case, reporting
/// how many it renamed.
///
/// It renames files and reads none of them: the contents are flatc's business.
pub fn rename_go_files(dir: &str) -> Result<usize, Error> {
    // Files are collected and sorted before anything moves: a rename during a walk
    // can have the walk visit the new name, and the dedup suffix depends on the
    // order names are seen.
    let mut paths: Vec<String> = walk(dir)
        .map_err(|e| Error::new(format!("scan {dir}: {e}")))?
        .into_iter()
        .filter(|e| !e.is_dir && ext(&e.path) == ".go")
        .map(|e| e.path)
        .collect();
    paths.sort();

    // Names are deduped only against each other, never against what is already on
    // disk. Two files in one batch can snake to the same name and the second must
    // take a suffix rather than destroy the first. But a file already in the
    // output directory is last run's output and must be overwritten: reserving it
    // would make a rerun accumulate create_sensor_request2.go and a package that
    // declares every type twice. That is only safe because callers rename inside
    // a directory this run populated; see `run_with_go_rename`.
    let mut used: HashMap<String, HashSet<String>> = HashMap::new();
    let mut todo = Vec::new();
    for path in paths {
        let (d, base) = split(&path);
        let (d, base) = (d.to_string(), base.to_string());
        if base == correct_name(&base, None) {
            // Already correct. Reserved without the extension, the key protokit's
            // Unique compares, so a later file in this batch does not rename onto
            // it; skipped so the pass is a no-op on an already-converted tree.
            let stem = base.strip_suffix(".go").unwrap_or(&base).to_string();
            used.entry(d).or_default().insert(stem);
            continue;
        }
        todo.push(Pending { path, dir: d, base });
    }

    let mut renamed = 0;
    for p in todo {
        let want = correct_name(&p.base, Some(used.entry(p.dir.clone()).or_default()));
        let target = join(&p.dir, &want);
        // A case-only rename is a no-op on a case-insensitive filesystem and a
        // real move elsewhere, so it goes through a temporary name.
        let tmp = join(&p.dir, &format!(".{want}.tmp"));
        fs::rename(&p.path, &tmp).map_err(|e| {
            let inner = path_err("rename", &format!("{} {tmp}", p.path), &e);
            Error::new(format!("rename {}: {inner}", p.path)).with_renamed(renamed)
        })?;
        fs::rename(&tmp, &target).map_err(|e| {
            let inner = path_err("rename", &format!("{tmp} {target}"), &e);
            Error::new(format!("rename {tmp} to {target}: {inner}")).with_renamed(renamed)
        })?;
        renamed += 1;
    }
    Ok(renamed)
}

/// Returns the Go file name a generated file should have. Passing no `used` set
/// asks "is this name already correct?" without reserving anything.
fn correct_name(base: &str, used: Option<&mut HashSet<String>>) -> String {
    let mut fresh = HashSet::new();
    let used = used.unwrap_or(&mut fresh);
    go_file_name(
        base.strip_suffix(".go").unwrap_or(base),
        GO_FILE_GUARD,
        used,
    )
}

/// Reports whether a target and language produce PascalCase Go file names. Only
/// flatc does: capnpc-go already names its output after the schema file.
pub fn go_files_need_renaming(target: &str, lang: &str) -> bool {
    target == "flatbuffers" && lang == "go"
}
