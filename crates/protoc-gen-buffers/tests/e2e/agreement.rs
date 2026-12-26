//! One slot per field, the same in every target, and a ledger that survives its
//! own file format.
//!
//! Every target reads the same slot for a field. If FlatBuffers put one at id 4
//! and Cap'n Proto at @5, a payload written by one and read by the other would
//! misalign. The plugin writes the ledger of a run to the path of `lock=`.

use crate::harness::{TARGETS, descriptor_set, run_kiln};
use buffers_core::ledger::{Lock, load_lock, parse_lock};
use std::fs;

/// Builds the ledger of the example protos through one target, from an empty one.
fn build(target: &str) -> (Lock, String) {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let lock = dir.path().join("buffers.lock");
    let params = [("target", target), ("lock", lock.to_str().unwrap_or(""))];
    if let Err(e) = run_kiln(&descriptor_set(), &dir.path().join("out"), &params) {
        panic!("build {target}: {e}");
    }
    let text = fs::read_to_string(&lock).unwrap_or_else(|e| panic!("read the ledger: {e}"));
    let parsed = load_lock(lock.to_str().unwrap_or("")).unwrap_or_else(|e| panic!("{e}"));
    (parsed, text)
}

#[test]
fn ordinals_agree_across_builds_and_never_clash() {
    let (a, _) = build("flatbuffers");
    let (b, _) = build("flatbuffers");
    assert!(
        a.equal(&b),
        "two builds of one proto tree disagree about slots"
    );
    assert!(
        !a.messages.is_empty(),
        "the ledger is empty; the fixture exercises nothing"
    );
    for m in &a.messages {
        let mut seen = std::collections::BTreeMap::new();
        for f in &m.fields {
            if let Some(other) = seen.insert(f.ordinal, f.name.clone()) {
                panic!(
                    "{}: {other} and {} both occupy ordinal {}",
                    m.node, f.name, f.ordinal
                );
            }
        }
    }
}

#[test]
fn the_ledger_is_the_same_whichever_target_writes_it() {
    let (first, first_text) = build(TARGETS[0]);
    for target in &TARGETS[1..] {
        let (other, text) = build(target);
        assert!(
            first.equal(&other),
            "{target} disagrees with {} about slots",
            TARGETS[0]
        );
        assert_eq!(first_text, text, "{target} wrote another ledger file");
    }
}

#[test]
fn a_ledger_round_trips() {
    let (schema, _) = build("flatbuffers");
    let data = schema.marshal();
    let back = parse_lock(data.as_bytes(), "test").unwrap_or_else(|e| panic!("parse: {e}"));
    assert!(
        schema.equal(&back),
        "a ledger did not survive a marshal and parse round trip"
    );
}
