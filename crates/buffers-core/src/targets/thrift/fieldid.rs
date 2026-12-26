//! The one place a proto field number does not fit a Thrift field id: a Thrift
//! id is a signed 16-bit integer, so it stops at 32767.

use crate::diag::{Diagnostic, Rule};

/// The largest field id Thrift can hold.
const MAX_FIELD_ID: i32 = 32767;

/// Whether a proto field number is representable as a Thrift field id, without
/// recording anything.
pub fn fits_field_id(number: i32) -> bool {
    (1..=MAX_FIELD_ID).contains(&number)
}

/// Reports an unrepresentable field number into `diags` and returns whether the
/// declaration may be emitted.
pub fn check_field_id(diags: &mut Vec<Diagnostic>, node: &str, kind: &str, number: i32) -> bool {
    if fits_field_id(number) {
        return true;
    }
    diags.push(Diagnostic {
        rule: Rule::Target,
        node: node.to_string(),
        message: format!(
            "proto field number {number} is above the Thrift ceiling of {MAX_FIELD_ID} \u{2014} a Thrift \
             field id is a signed 16-bit integer \u{2014} so this {kind} is omitted; thrift itself only warns \
             and then truncates the id into sixteen bits, which would put two fields in one slot"
        ),
        hint: format!(
            "renumber the field below {MAX_FIELD_ID}, or exclude it from this target with \
             (buffers.v1.field).targets so the omission is declared rather than diagnosed"
        ),
    });
    false
}
