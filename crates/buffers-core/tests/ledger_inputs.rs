//! Every ledger the baseline cases hand to the Go tool (`cases/lockerr/files.*`)
//! goes through the reader here, and the outcome must be the one the Go tool had:
//! the same parse error text, or no error at all.

use buffers_core::ledger::parse_lock;
use std::path::{Path, PathBuf};

/// What yaml.v3 says before the line number of a syntax error. The YAML reader
/// here words those errors differently; the check there is only that both fail.
const GO_SYNTAX_ERROR: &str = "parse buffers.lock: yaml: line ";

/// Cases where the run never reads the file (the ledger is switched off).
const NEVER_READ: [&str; 1] = ["lock-malformed-off"];

/// The repository root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn every_baseline_input_reads_as_the_go_tool_read_it() {
    let cases = root().join("testdata/_baseline/cases/lockerr");
    let expected = root().join("testdata/_baseline/expected/lockerr");
    let mut seen = 0;
    for e in std::fs::read_dir(&cases).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Some(case) = name.strip_prefix("files.") else {
            continue;
        };
        let Ok(data) = std::fs::read(e.path().join("buffers.lock")) else {
            continue;
        };
        let stderr =
            std::fs::read_to_string(expected.join(case).join("stderr")).unwrap_or_default();
        let got = parse_lock(&data, "buffers.lock");
        seen += 1;
        match got {
            Ok(_) => assert!(
                !stderr.contains("parse buffers.lock"),
                "{case}: Go refused it"
            ),
            Err(_) if NEVER_READ.contains(&case) => {}
            Err(err) if stderr.contains(GO_SYNTAX_ERROR) => {
                assert!(
                    err.starts_with("parse buffers.lock: yaml: "),
                    "{case}: {err}"
                );
            }
            Err(err) => assert!(
                stderr.contains(&err),
                "{case}: got {err:?}, Go said {stderr:?}"
            ),
        }
    }
    assert!(seen >= 30, "only {seen} inputs found");
}
