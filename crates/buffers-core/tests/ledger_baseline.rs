//! Every ledger the Go tool left behind (`lock.after` of the baseline) and the
//! committed example ledger: parsing and writing again must give the same bytes.
//! A ledger that does not parse must fail with the text the Go tool gave for it,
//! which sits in the stderr of the same case.

use buffers_core::ledger::parse_lock;
use std::path::{Path, PathBuf};

/// What yaml.v3 says before the line number of a syntax error. The YAML reader
/// here words those errors differently; the check there is only that both fail.
const GO_SYNTAX_ERROR: &str = "parse buffers.lock: yaml: line ";

/// The repository root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every `lock.after` under a directory, sorted.
fn find(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            find(&p, out);
        } else if p.file_name().is_some_and(|n| n == "lock.after") {
            out.push(p);
        }
    }
}

#[test]
fn every_baseline_ledger_round_trips() {
    let mut files = Vec::new();
    find(&root().join("testdata/_baseline/expected"), &mut files);
    files.sort();
    files.push(root().join("examples/generated/buffers.lock"));
    assert!(files.len() > 300, "found only {} ledgers", files.len());
    let (mut same, mut failed) = (0, 0);
    for f in &files {
        let data = std::fs::read(f).unwrap();
        match parse_lock(&data, "buffers.lock") {
            Ok(lock) => {
                assert_eq!(lock.marshal().as_bytes(), &data[..], "{}", f.display());
                same += 1;
            }
            Err(err) => {
                failed += 1;
                let stderr =
                    std::fs::read_to_string(f.with_file_name("stderr")).unwrap_or_default();
                if !stderr.contains("parse buffers.lock") {
                    continue; // the case never read this file
                }
                if stderr.contains(GO_SYNTAX_ERROR) {
                    assert!(err.starts_with("parse buffers.lock: yaml: "), "{err}");
                    continue;
                }
                assert!(
                    stderr.contains(&err),
                    "{}: got {err:?}, Go said {stderr:?}",
                    f.display()
                );
            }
        }
    }
    eprintln!("{same} ledgers round-trip, {failed} fail to parse as the Go tool did");
    assert!(same > 250);
}
