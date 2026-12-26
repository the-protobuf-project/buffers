//! A pin of 0 means "no pin" (Go: `slots.go` sets `HasPin` to `Ordinal != 0`).
//! The rule lives in the input type, so no caller has to remember it.

use buffers_core::ledger::{
    MethodInput, OrdinalSource, SlotInput, assign_enum_ordinals, assign_method_ordinals,
};
use std::collections::BTreeMap;

#[test]
fn pinned_zero_is_not_a_pin() {
    assert_eq!(SlotInput::new("m.a", "a", 1).pinned(0).pin(), None);
    assert_eq!(SlotInput::new("m.a", "a", 1).pinned(5).pin(), Some(5));
    assert_eq!(SlotInput::new("m.a", "a", 1).pin(), None);
}

#[test]
fn a_zero_pin_leaves_the_derived_ordinal() {
    let values = [SlotInput::new("e.A", "A", 3).pinned(0)];
    let mut sink = Vec::new();
    let got = assign_enum_ordinals(&values, &BTreeMap::new(), &mut |d| sink.push(d));
    assert_eq!(got[0].source, OrdinalSource::Derived);
    // Enum ordinals are contiguous from 0, whatever the value's number.
    assert_eq!(got[0].ordinal, 0);
    assert!(sink.is_empty());
}

#[test]
fn a_zero_method_pin_is_no_pin() {
    let methods = [MethodInput::new("s.A", "A").pinned(0)];
    let mut sink = Vec::new();
    let got = assign_method_ordinals(&methods, &BTreeMap::new(), &mut |d| sink.push(d));
    assert_eq!(got[0].source, OrdinalSource::Derived);
    assert_eq!(got[0].ordinal, 0);
}
