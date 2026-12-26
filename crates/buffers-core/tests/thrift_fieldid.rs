//! Port of the Go `fieldid_test.go` of the Thrift target: the field id ceiling.

use buffers_core::diag::Rule;
use buffers_core::targets::thrift::fieldid::{check_field_id, fits_field_id};

#[test]
fn the_field_id_ceiling_is_the_signed_16_bit_maximum() {
    let cases = [
        (1, true),
        (32767, true),
        (32768, false),
        (536_870_911, false),
    ];
    for (number, want) in cases {
        assert_eq!(fits_field_id(number), want, "{number}");
    }
}

#[test]
fn an_oversized_field_is_diagnosed() {
    let mut diags = Vec::new();
    assert!(!check_field_id(&mut diags, "p.M.f", "field", 40000));
    assert_eq!(diags.len(), 1);
    let d = &diags[0];
    assert_eq!(d.rule, Rule::Target);
    assert!(
        d.message.contains("40000") && d.message.contains("32767"),
        "{}",
        d.message
    );

    let mut diags = Vec::new();
    assert!(check_field_id(&mut diags, "p.M.f", "field", 32767));
    assert!(diags.is_empty());
}

#[test]
fn zero_and_negative_numbers_do_not_fit() {
    assert!(!fits_field_id(0));
    assert!(!fits_field_id(-1));
}
