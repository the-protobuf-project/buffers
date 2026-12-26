//! What the kit must show of a target that is not written yet.

use super::{compare_target, counts};
use buffers_core::targets::not_implemented;

/// Runs that the shell refuses before a target is reached, whose error the kit
/// finds worded differently from Go: the ledger reader says "yaml: unmarshal
/// errors" where Go says "yaml: line 2: found a tab character that violates
/// indentation". They are the ledger's to fix; when it does, this list shrinks.
const KNOWN_ERROR_WORDS: [(&str, &str, &str); 1] = [("capnp", "lockerr", "lock-malformed")];

/// Compares a target that is a stub and checks what the kit makes of every run:
/// the count of runs is the baseline's; each run that reaches the target is
/// different, and says that the target is not implemented; each run that the
/// shell refuses first is the same as the baseline, bar the known ones.
pub fn check_stub(name: &str) {
    let report = compare_target(name);
    assert_eq!(report.runs.len(), counts(name).protoc, "{name}");
    let (reached, refused): (Vec<_>, Vec<_>) = report.runs.iter().partition(|r| r.rendered);
    assert!(!reached.is_empty(), "{name}: no run reached the target");
    let msg = not_implemented(name);
    for r in &reached {
        let id = format!("{}/{}", r.case, r.run);
        assert!(r.stderr.contains(&msg), "{id}: {:?}", r.stderr);
        assert!(!r.differences.is_empty(), "{id}: same as the baseline");
    }
    let bad: Vec<(&str, &str)> = refused
        .iter()
        .filter(|r| !r.differences.is_empty())
        .map(|r| (r.case.as_str(), r.run.as_str()))
        .collect();
    let known: Vec<(&str, &str)> = KNOWN_ERROR_WORDS
        .iter()
        .filter(|(t, ..)| *t == name)
        .map(|(_, c, r)| (*c, *r))
        .collect();
    assert_eq!(bad, known, "{name}: refused before the target, and different");
    eprintln!(
        "{name}: {} runs, {} reach the target, {} refused before it",
        report.runs.len(),
        reached.len(),
        refused.len()
    );
}
