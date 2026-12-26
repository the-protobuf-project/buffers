//! Port of `ordinal_assign_test.go`: precedence between derivation, the ledger
//! and a pin, and whether each disagreement is reported.

use buffers_core::diag::Diagnostic;
use buffers_core::ledger::{
    OrdinalSource, ReservedRange, SlotInput, assign_enum_ordinals, assign_field_ordinals,
    join_numbers,
};
use std::collections::BTreeMap;

/// The option spelling a plugin would supply through its vocabulary.
const TEST_PIN: &str = "(test.v1.field).ordinal";

/// Runs the field pass and collects the diagnostics.
fn run(
    fields: &[SlotInput],
    reserved: &[ReservedRange],
    locked: &BTreeMap<i32, i32>,
    pin: &str,
) -> (
    Vec<buffers_core::ledger::Assignment>,
    Vec<buffers_core::ledger::Slot>,
    Vec<Diagnostic>,
) {
    let mut diags = Vec::new();
    let (a, s) = assign_field_ordinals("m", fields, reserved, locked, &mut |d| diags.push(d), pin);
    (a, s, diags)
}

#[test]
fn ledger_outranks_derivation_and_reports_the_disagreement() {
    let fields = [SlotInput::new("m.a", "a", 1), SlotInput::new("m.b", "b", 4)];
    let locked = BTreeMap::from([(1, 0), (4, 3)]);
    let (got, _, diags) = run(&fields, &[], &locked, TEST_PIN);
    assert_eq!(got[1].ordinal, 3);
    assert_eq!(got[1].source, OrdinalSource::Locked);
    assert!(
        !diags.is_empty(),
        "the ledger overrode derivation with no diagnostic"
    );
}

#[test]
fn pin_outranks_the_ledger() {
    let fields = [SlotInput::new("m.a", "a", 1).pinned(7)];
    let (got, _, diags) = run(&fields, &[], &BTreeMap::from([(1, 0)]), TEST_PIN);
    assert_eq!((got[0].ordinal, got[0].source), (7, OrdinalSource::Pinned));
    assert!(
        !diags.is_empty(),
        "a pin contradicting the ledger must be reported"
    );
    assert_eq!(
        diags[0].message,
        "(test.v1.field).ordinal pins 7, but buffers.lock records 0; the pin wins and the ledger will be rewritten"
    );
}

#[test]
fn colliding_pins_are_reported() {
    let fields = [
        SlotInput::new("m.a", "a", 1).pinned(2),
        SlotInput::new("m.b", "b", 2).pinned(2),
    ];
    let (_, _, diags) = run(&fields, &[], &BTreeMap::new(), TEST_PIN);
    assert!(
        diags.iter().any(|d| d.message.contains("already taken")),
        "{diags:?}"
    );
}

#[test]
fn hints_read_correctly_without_a_vocabulary() {
    let fields = [
        SlotInput::new("m.a", "a", 1).pinned(2),
        SlotInput::new("m.b", "b", 2).pinned(2),
    ];
    let (_, _, diags) = run(&fields, &[], &BTreeMap::from([(1, 0)]), "");
    assert!(!diags.is_empty());
    for d in &diags {
        for text in [&d.message, &d.hint] {
            assert!(
                !text.contains("the an ") && !text.contains(" the  "),
                "{text:?}"
            );
            assert!(!text.contains("()"), "{text:?}");
        }
    }
    assert!(
        diags
            .iter()
            .any(|d| d.message.starts_with("an explicit ordinal pins 2"))
    );
    assert!(
        diags
            .iter()
            .any(|d| d.hint.ends_with("remove one of the ordinal pins"))
    );
}

#[test]
fn enum_ordinals_are_contiguous_from_zero() {
    let values = [
        SlotInput::new("e.UNSPECIFIED", "UNSPECIFIED", 0),
        SlotInput::new("e.LIDAR", "LIDAR", 1),
        SlotInput::new("e.LEGACY", "LEGACY", 40),
    ];
    let got = assign_enum_ordinals(&values, &BTreeMap::new(), &mut |_| {});
    let ords: Vec<i32> = got.iter().map(|a| a.ordinal).collect();
    assert_eq!(ords, vec![0, 1, 2]);
}

#[test]
fn join_numbers_collapses_runs_into_reserved_syntax() {
    let cases: [(&[i32], &str); 5] = [
        (&[3], "3"),
        (&[3, 4], "3, 4"),
        (&[3, 4, 5], "3 to 5"),
        (&[3, 4, 5, 9], "3 to 5, 9"),
        (&[2, 7, 8, 9, 20], "2, 7 to 9, 20"),
    ];
    for (input, want) in cases {
        assert_eq!(join_numbers(input), want, "{input:?}");
    }
    assert_eq!(join_numbers(&[]), "");
}

#[test]
fn pin_onto_a_reserved_slot_is_reported() {
    let fields = [
        SlotInput::new("m.a", "a", 1),
        SlotInput::new("m.c", "c", 3).pinned(1),
    ];
    let r = [ReservedRange { start: 2, end: 2 }];
    let (_, slots, diags) = run(&fields, &r, &BTreeMap::new(), TEST_PIN);
    assert!(
        diags
            .iter()
            .any(|d| d.message.contains("reserved field number 2")),
        "{diags:?}"
    );
    assert!(
        slots.iter().all(|s| s.ordinal != 1),
        "placeholder kept at the pinned ordinal"
    );
}

#[test]
fn enum_aliases_share_an_ordinal_without_leaving_a_gap() {
    let values = [
        SlotInput::new("e.UNSPECIFIED", "UNSPECIFIED", 0),
        SlotInput::new("e.RUNNING", "RUNNING", 1),
        SlotInput::new("e.ACTIVE", "ACTIVE", 1),
        SlotInput::new("e.DONE", "DONE", 2),
    ];
    let got = assign_enum_ordinals(&values, &BTreeMap::new(), &mut |_| {});
    let want = [
        ("e.UNSPECIFIED", 0),
        ("e.RUNNING", 1),
        ("e.ACTIVE", 1),
        ("e.DONE", 2),
    ];
    for (a, (node, ord)) in got.iter().zip(want) {
        assert_eq!((a.node.as_str(), a.ordinal), (node, ord));
    }
    for ordinal in 0..3 {
        assert!(
            got.iter().any(|a| a.ordinal == ordinal),
            "ordinal {ordinal} never assigned"
        );
    }
}
