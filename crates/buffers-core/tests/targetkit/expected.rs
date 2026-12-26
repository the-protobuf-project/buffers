//! What the baseline recorded for a run, and what a run leaves here.

use super::compare::Observed;
use super::runs::Run;
use crate::model::cases::baseline;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Reads a file, or fails naming it.
fn read(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every file below a directory, by path with forward slashes. A directory that
/// is not there holds none.
pub fn tree(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(base, &p, out);
            } else if let Ok(rel) = p.strip_prefix(base) {
                out.insert(rel.to_string_lossy().replace('\\', "/"), read(&p));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// Drops what protoc says about its own compile of the protos: a warning line
/// that starts with `proto/`. The kit does not run protoc on the protos.
fn without_protoc_warnings(text: &str) -> String {
    text.split_inclusive('\n')
        .filter(|l| !(l.starts_with("proto/") && l.contains(": warning: ")))
        .collect()
}

/// The recorded run: exit status, stderr, files and the ledger it left.
pub fn expected(run: &Run) -> Observed {
    let dir = baseline().join("expected").join(&run.case).join(&run.name);
    let text = |name: &str| String::from_utf8_lossy(&read(&dir.join(name))).into_owned();
    let exit = text("exit");
    Observed {
        exit: exit
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("{}/exit: not a number: {exit:?}", dir.display())),
        stderr: without_protoc_warnings(&text("stderr")),
        files: tree(&dir.join("files")),
        lock: dir.join("lock.after").is_file().then(|| read(&dir.join("lock.after"))),
    }
}
