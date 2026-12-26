//! What the kit must hold of a target, whether it is written or still a stub.

use super::{compare_target, counts};

/// Runs that the shell refuses before a target is reached, whose error the kit
/// finds worded differently from Go: the ledger reader says "yaml: unmarshal
/// errors" where Go says "yaml: line 2: found a tab character that violates
/// indentation". They are the ledger's to fix; when it does, this list shrinks.
const KNOWN_ERROR_WORDS: [(&str, &str, &str); 1] = [("capnp", "lockerr", "lock-malformed")];

/// Runs every run of a target through the kit and checks what does not depend
/// on the target: the count of runs compared is the baseline's, some run
/// reaches the target, and each run that the shell refuses first is the same
/// as the baseline, bar the known ones. What the target renders is not looked
/// at, so this holds for a stub and for a written target alike.
pub fn check_stub(name: &str) {
    let report = compare_target(name);
    assert_eq!(report.runs.len(), counts(name).protoc, "{name}");
    let (reached, refused): (Vec<_>, Vec<_>) = report.runs.iter().partition(|r| r.rendered);
    assert!(!reached.is_empty(), "{name}: no run reached the target");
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
