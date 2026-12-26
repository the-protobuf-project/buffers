//! Which slots of the old ledger a run keeps: those it does not speak for.

use buffers_core::ledger::{Lock, keep_unseen, parse_lock};
use std::collections::BTreeSet;

/// A ledger with one-field messages, one-value enums and one-method services.
fn ledger(messages: &[&str], enums: &[&str], services: &[&str]) -> Lock {
    let mut text = String::from("version: 1\n");
    let mut section = |title: &str, item: &str, list: &str, entry: &str, nodes: &[&str]| {
        if !nodes.is_empty() {
            text.push_str(&format!("{title}:\n"));
        }
        for n in nodes {
            text.push_str(&format!("  - {item}: {n}\n    {list}:\n      - {entry}\n"));
        }
    };
    section(
        "messages",
        "message",
        "fields",
        "{number: 1, ordinal: 0, name: x}",
        messages,
    );
    section(
        "enums",
        "enum",
        "values",
        "{number: 0, ordinal: 0, name: Z}",
        enums,
    );
    section(
        "services",
        "service",
        "methods",
        "{name: G, ordinal: 0}",
        services,
    );
    parse_lock(text.as_bytes(), "test").unwrap_or_else(|e| panic!("{e}"))
}

/// The nodes of a ledger, in its order.
fn nodes(l: &Lock) -> Vec<&str> {
    let messages = l.messages.iter().map(|m| m.node.as_str());
    let enums = l.enums.iter().map(|e| e.node.as_str());
    messages
        .chain(enums)
        .chain(l.services.iter().map(|s| s.node.as_str()))
        .collect()
}

/// The merge of a run over `packages` that knows the messages `known`.
fn merge(new: Lock, old: &Lock, packages: &[&str], known: &[&str]) -> Lock {
    let packages: BTreeSet<String> = packages.iter().map(|p| p.to_string()).collect();
    let known: Vec<String> = known.iter().map(|k| k.to_string()).collect();
    // The borrows end with the merge, as the ledger it gives owns its records.
    keep_unseen(new, old, &packages, known.iter().map(String::as_str))
}

#[test]
fn other_packages_stay_and_the_result_is_sorted() {
    let old = ledger(&["a.v1.M", "c.v1.M"], &["a.v1.E"], &["c.v1.S"]);
    let new = ledger(&["b.v1.M"], &["b.v1.E"], &["b.v1.S"]);
    let got = merge(new, &old, &["b.v1"], &["b.v1.M"]);
    assert_eq!(
        nodes(&got),
        [
            "a.v1.M", "b.v1.M", "c.v1.M", "a.v1.E", "b.v1.E", "b.v1.S", "c.v1.S"
        ]
    );
    assert_eq!(got.field_slots("c.v1.M").get(&1), Some(&0), "indexed");
    let text = got.marshal();
    assert_eq!(
        parse_lock(text.as_bytes(), "again").unwrap().marshal(),
        text
    );
    assert!(text.contains("name: x"), "the names stay: {text}");
}

#[test]
fn what_was_deleted_from_a_package_of_the_run_goes() {
    let old = ledger(
        &["a.v1.Gone", "a.v1.Gone.Inner", "a.v1.M"],
        &["a.v1.M.E"],
        &["a.v1.S"],
    );
    let got = merge(ledger(&["a.v1.M"], &[], &[]), &old, &["a.v1"], &["a.v1.M"]);
    assert_eq!(nodes(&got), ["a.v1.M"]);
}

#[test]
fn a_package_does_not_speak_for_the_packages_below_it() {
    let old = ledger(&["a.M", "a.v1.M"], &[], &[]);
    let got = merge(ledger(&["a.N"], &[], &[]), &old, &["a"], &["a.N"]);
    assert_eq!(nodes(&got), ["a.N", "a.v1.M"]);
    let got = merge(ledger(&["N"], &[], &[]), &old, &[""], &["N"]);
    assert_eq!(nodes(&got), ["N", "a.M", "a.v1.M"]);
}

/// A message without fields is not in a ledger, but what is in it belongs to
/// its package.
#[test]
fn a_type_inside_a_message_without_fields_belongs_to_the_package() {
    let old = ledger(&["a.v1.Empty.Gone"], &[], &[]);
    let got = merge(ledger(&[], &[], &[]), &old, &["a.v1"], &["a.v1.Empty"]);
    assert!(nodes(&got).is_empty());
}

#[test]
fn a_run_over_everything_changes_nothing() {
    let new = ledger(&["a.v1.M"], &["a.v1.E"], &["a.v1.S"]);
    let old = ledger(&["a.v1.M", "a.v1.Old"], &[], &[]);
    let want = new.marshal();
    assert_eq!(merge(new, &old, &["a.v1"], &["a.v1.M"]).marshal(), want);
}
