//! One run of the plugin's shell, shown as protoc shows it.

use super::compare::Observed;
use super::expected::tree;
use super::protoc::show;
use super::runs::Run;
use super::work::{prepare, request};
use crate::{run, seam};
use std::fs;

/// What came of running a run.
pub struct Ran {
    /// What protoc would have left.
    pub observed: Observed,
    /// Whether the run got as far as the target.
    pub rendered: bool,
}

/// Runs the plugin's shell on the request of a run, in a fresh work directory,
/// as the protoc host of the baseline did, and collects what it left: the files
/// below `out`, the ledger in the work directory, the exit status and stderr.
/// The directory is removed afterwards. A run that cannot be set up fails here.
pub fn run_one(target: &str, r: &Run) -> Ran {
    let dir = prepare(target, r);
    let req = request(target, &dir, &r.params);
    seam::take_rendered();
    let outcome = run::execute(&[], &req);
    let rendered = seam::take_rendered();
    let shown = show(&outcome, &req);
    for (name, content) in &shown.files {
        let path = dir.join("out").join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|e| panic!("{}: {e}", parent.display()));
        }
        fs::write(&path, content).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }
    let lock = dir.join("buffers.lock");
    let observed = Observed {
        exit: shown.exit,
        // The plugin names the ledger by the path it was given, which here is
        // below the work directory; the baseline's was relative.
        stderr: shown.stderr.replace(&format!("{}/", dir.display()), ""),
        files: tree(&dir.join("out")),
        lock: lock.is_file().then(|| fs::read(&lock).unwrap_or_default()),
    };
    let _ = fs::remove_dir_all(&dir);
    Ran { observed, rendered }
}
