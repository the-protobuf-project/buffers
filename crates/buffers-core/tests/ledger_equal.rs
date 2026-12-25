//! Go's `Lock.Equal` reads a key the other ledger lacks as ordinal 0, so some
//! ledgers that differ compare equal. The port keeps that.

use buffers_core::ledger::{EnumSlots, Lock, MessageSlots, MethodEntry, ServiceSlots, SlotEntry};

/// A ledger of one message whose fields are (number, ordinal).
fn msg(fields: &[(i32, i32)]) -> Lock {
    let fields = fields
        .iter()
        .map(|&(number, ordinal)| SlotEntry {
            number,
            ordinal,
            name: String::new(),
        })
        .collect();
    let m = MessageSlots {
        node: "m".into(),
        fields,
    };
    Lock::from_parts(1, vec![m], vec![], vec![])
}

/// A ledger of one service whose methods are (name, ordinal).
fn svc(methods: &[(&str, i32)]) -> Lock {
    let methods = methods
        .iter()
        .map(|&(name, ordinal)| MethodEntry {
            name: name.into(),
            ordinal,
        })
        .collect();
    let s = ServiceSlots {
        node: "s".into(),
        methods,
    };
    Lock::from_parts(1, vec![], vec![], vec![s])
}

#[test]
fn a_differing_key_with_ordinal_zero_compares_equal() {
    assert!(msg(&[(1, 0)]).equal(&msg(&[(2, 0)])));
    assert!(msg(&[(2, 0)]).equal(&msg(&[(1, 0)])));
}

#[test]
fn a_differing_key_with_a_nonzero_ordinal_compares_unequal() {
    assert!(!msg(&[(1, 3)]).equal(&msg(&[(2, 3)])));
    assert!(!msg(&[(1, 3)]).equal(&msg(&[(2, 0)])));
}

#[test]
fn equal_is_not_symmetric_as_in_go() {
    // Only the receiver's entries are looked up in the other ledger.
    let a = msg(&[(1, 0)]);
    let b = msg(&[(2, 3)]);
    assert!(a.equal(&b));
    assert!(!b.equal(&a));
}

#[test]
fn methods_follow_the_same_rule() {
    assert!(svc(&[("a", 0)]).equal(&svc(&[("b", 0)])));
    assert!(!svc(&[("a", 1)]).equal(&svc(&[("b", 1)])));
}

#[test]
fn enums_follow_the_same_rule() {
    let e = |n| {
        let slot = SlotEntry {
            number: n,
            ordinal: 0,
            name: String::new(),
        };
        let e = EnumSlots {
            node: "e".into(),
            values: vec![slot],
        };
        Lock::from_parts(1, vec![], vec![e], vec![])
    };
    assert!(e(1).equal(&e(2)));
}

#[test]
fn different_sizes_or_nodes_still_differ() {
    assert!(!msg(&[(1, 0)]).equal(&msg(&[(1, 0), (2, 0)])));
    assert!(!msg(&[(1, 0)]).equal(&Lock::new()));
    assert!(!svc(&[("a", 0)]).equal(&svc(&[])));
}
