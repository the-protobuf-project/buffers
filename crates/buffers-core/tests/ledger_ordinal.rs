//! Port of `ordinal_test.go`: derivation, sparse numbers in, dense slots out.

use buffers_core::diag::Diagnostic;
use buffers_core::ledger::{
    MAX_ORDINAL_SPACE, ReservedRange, derive_ordinals, report_unreserved_gaps,
};

/// A single-number reserved range.
fn one(n: i32) -> ReservedRange {
    ReservedRange { start: n, end: n }
}

#[test]
fn derive_ordinals_is_dense_and_zero_based() {
    let d = derive_ordinals(&[1, 2, 3], &[]);
    assert!(!d.truncated);
    assert!(d.held.is_empty());
    for (number, want) in [(1, 0), (2, 1), (3, 2)] {
        assert_eq!(d.ordinals[&number], want, "field {number}");
    }
}

#[test]
fn derive_ordinals_skips_leading_numbers() {
    let d = derive_ordinals(&[5, 6, 7], &[]);
    for (number, want) in [(5, 0), (6, 1), (7, 2)] {
        assert_eq!(d.ordinals[&number], want, "field {number}");
    }
}

#[test]
fn reserved_holds_the_slot_of_a_deleted_field() {
    let before = derive_ordinals(&[1, 2, 3, 4, 5], &[]);
    let after = derive_ordinals(&[1, 2, 4, 5], &[one(3)]);
    for number in [1, 2, 4, 5] {
        assert_eq!(
            before.ordinals[&number], after.ordinals[&number],
            "field {number} moved"
        );
    }
    assert_eq!(after.held, vec![3]);
    assert_eq!(after.ordinals[&3], 2);
}

#[test]
fn unreserved_deletion_moves_every_later_field() {
    let before = derive_ordinals(&[1, 2, 3, 4, 5], &[]);
    let after = derive_ordinals(&[1, 2, 4, 5], &[]);
    assert_ne!(before.ordinals[&4], after.ordinals[&4]);
    assert_eq!((after.ordinals[&4], after.ordinals[&5]), (2, 3));

    let mut diags: Vec<Diagnostic> = Vec::new();
    report_unreserved_gaps("m", &[1, 2, 4, 5], &after.ordinals, &mut |d| diags.push(d));
    assert_eq!(diags.len(), 1);
    assert!(
        diags[0].hint.contains("reserved 3;"),
        "hint {:?}",
        diags[0].hint
    );
}

#[test]
fn reserved_above_the_live_fields_is_not_expanded() {
    let r = ReservedRange {
        start: 100,
        end: 536_870_911,
    };
    let d = derive_ordinals(&[1, 2, 3], &[r]);
    assert!(!d.truncated);
    assert!(d.held.is_empty());
    assert_eq!(d.ordinals.len(), 3);
}

#[test]
fn ordinal_space_is_bounded() {
    let r = ReservedRange {
        start: 2,
        end: 59_999,
    };
    let d = derive_ordinals(&[1, 60_000], &[r]);
    assert!(d.truncated);
    assert!(d.held.len() <= MAX_ORDINAL_SPACE);
}

#[test]
fn truncation_derives_from_the_live_fields_alone() {
    let live = [1, 60_000];
    let r = ReservedRange {
        start: 2,
        end: 59_999,
    };
    let d = derive_ordinals(&live, &[r]);
    assert!(d.truncated);
    assert!(d.held.is_empty());
    assert_eq!(d.ordinals, derive_ordinals(&live, &[]).ordinals);
}

#[test]
fn gap_reports_stop_at_sixteen_numbers() {
    let numbers = [1, 100];
    let d = derive_ordinals(&numbers, &[]);
    let mut diags: Vec<Diagnostic> = Vec::new();
    report_unreserved_gaps("m", &numbers, &d.ordinals, &mut |x| diags.push(x));
    assert_eq!(diags.len(), 1);
    assert_eq!(
        diags[0].message,
        "field numbers 2 to 17 are unused and not reserved, so ordinals are assigned as if they never existed"
    );
}

#[test]
fn the_cap_is_reached_exactly_at_8192_numbers() {
    // 2 live numbers plus 8190 reserved fit; one more is truncated.
    let fits = derive_ordinals(
        &[1, 8192],
        &[ReservedRange {
            start: 2,
            end: 8191,
        }],
    );
    assert!(!fits.truncated);
    assert_eq!(fits.held.len(), 8190);
    let over = derive_ordinals(
        &[1, 8193],
        &[ReservedRange {
            start: 2,
            end: 8192,
        }],
    );
    assert!(over.truncated);
}
