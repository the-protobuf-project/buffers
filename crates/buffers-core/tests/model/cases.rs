//! The baseline cases: where their protos are, and the request kiln makes of them.

use buffers_core::graph::{Options, Schema, build};
use kiln_abi::plugin::Options as PluginOptions;
use kiln_abi::plugintest;
use std::path::{Path, PathBuf};

/// The repository root.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The directory of the recorded baseline.
pub fn baseline() -> PathBuf {
    root().join("testdata/_baseline")
}

/// The names of the cases that have a recording with the extension, sorted.
pub fn recorded(ext: &str) -> Vec<String> {
    let dir = baseline().join("model");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.strip_suffix(&format!(".{ext}")).map(str::to_string)
        })
        .collect();
    names.sort();
    names
}

/// Copies a file or a directory, as the recording script's link file asks.
fn copy(from: &Path, to: &Path) {
    if from.is_dir() {
        std::fs::create_dir_all(to).unwrap_or_else(|e| panic!("{}: {e}", to.display()));
        for e in std::fs::read_dir(from)
            .unwrap_or_else(|e| panic!("{}: {e}", from.display()))
            .flatten()
        {
            copy(&e.path(), &to.join(e.file_name()));
        }
    } else {
        std::fs::create_dir_all(to.parent().unwrap_or(to)).unwrap_or_else(|e| panic!("{e}"));
        std::fs::copy(from, to).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
    }
}

/// Lays the protos of a case out in a fresh directory: its own, then what its
/// link file maps in from the repository, as the recording did.
fn layout(case: &str) -> PathBuf {
    // One directory for each call: tests of one binary run in parallel, and one that
    // clears a shared directory would take the files from another that fills it.
    static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let work = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("model-{case}-{n}"));
    let _ = std::fs::remove_dir_all(&work);
    let dir = baseline().join("cases").join(case);
    if dir.join("proto").is_dir() {
        copy(&dir.join("proto"), &work.join("proto"));
    }
    if let Ok(link) = std::fs::read_to_string(dir.join("link")) {
        for line in link.lines().filter(|l| !l.trim().is_empty()) {
            let (src, dst) = line
                .split_once(' ')
                .unwrap_or_else(|| panic!("bad link line {line}"));
            copy(&root().join(src), &work.join(dst.trim()));
        }
    }
    std::fs::create_dir_all(work.join("proto")).unwrap_or_else(|e| panic!("{e}"));
    work
}

/// Builds the graph of a case as a plugin run would: kiln compiles every proto
/// of it, and the graph is built from the request with the given options. The
/// result is the schema, or the text of the error of the build.
pub fn build_case(case: &str, opts: &Options) -> Result<Schema, String> {
    let work = layout(case);
    let include = baseline().join("include");
    let req = plugintest::request_with(work.join("proto"), "", [&include]);
    let mut out = None;
    plugintest::generate(&PluginOptions::default(), &req, |g| {
        out = Some(build(g, opts));
        Ok(())
    });
    let _ = std::fs::remove_dir_all(&work);
    out.unwrap_or_else(|| Err("the generator did not run".to_string()))
}

/// The model text of a case, built with the ledger off and no strictness, as
/// the recording was.
pub fn model_of(case: &str) -> String {
    let schema = build_case(case, &Options::default()).unwrap_or_else(|e| panic!("{case}: {e}"));
    super::dump::schema(&schema)
}
