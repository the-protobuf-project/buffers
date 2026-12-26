//! The mapping from neutral ordinals to FlatBuffers ids, ported from the Go
//! `plan_test.go` and `plan_union_test.go`.
//!
//! It is the subtlest logic in this target and the least visible in a golden
//! file: a union consumes two ids, and getting it wrong is not a compile error
//! but a vtable whose offsets are one slot off from what the last build wrote.

use buffers_core::graph::{Field, Kind, Oneof};
use buffers_core::ledger::Slot;
use buffers_core::targets::flatbuffers::plan::{Planned, plan_slots, union_arms};

/// A minimal string field for planning.
fn field(name: &str, number: i32, ordinal: i32) -> Field {
    let mut f = Field::new(&format!("m.{name}"), name, number, Kind::String);
    f.ordinal = ordinal;
    f
}

/// A oneof with the given arms, which are marked as its arms.
fn oneof(name: &str, union_name: &str, arms: &mut [&mut Field]) -> Oneof {
    let one = Oneof {
        node: format!("m.{name}"),
        name: name.to_string(),
        doc: String::new(),
        parent: "m".to_string(),
        union_name: union_name.to_string(),
        skip: false,
        fields: arms.iter().map(|f| f.node.clone()).collect(),
    };
    for f in arms.iter_mut() {
        f.oneof = Some(one.node.clone());
    }
    one
}

/// The kind of a plan entry, as a word.
fn kind(p: &Planned<'_>) -> &'static str {
    match p {
        Planned::Field { .. } => "field",
        Planned::Union { .. } => "union",
        Planned::Placeholder { .. } => "placeholder",
    }
}

/// The names of fields.
fn names(fs: &[&Field]) -> Vec<String> {
    fs.iter().map(|f| f.name.clone()).collect()
}

#[test]
fn plain_fields_take_consecutive_ids() {
    let fields = [field("a", 1, 0), field("b", 2, 1), field("c", 3, 2)];
    let got = plan_slots(&fields, &[], &[]);
    assert_eq!(got.len(), 3);
    for (i, s) in got.iter().enumerate() {
        assert_eq!((kind(s), s.id()), ("field", i as i32), "slot {i}");
    }
}

#[test]
fn union_consumes_two_ids_and_names_the_second() {
    // The hidden discriminant takes the id before the value's, so the union
    // occupies a pair and the id in the schema is the second of them.
    let (mut x, mut y) = (field("x", 2, 1), field("y", 3, 2));
    let one = oneof("p", "MPayload", &mut [&mut x, &mut y]);
    let fields = [field("a", 1, 0), x, y, field("b", 4, 3)];
    let oneofs = [one];
    let got = plan_slots(&fields, &[], &oneofs);
    assert_eq!(got.len(), 3, "a, the union, b: the arms share one slot");
    assert_eq!((kind(&got[0]), got[0].id()), ("field", 0));
    assert_eq!(kind(&got[1]), "union");
    assert_eq!(got[1].id(), 2, "the discriminant takes 1, the value 2");
    assert_eq!((kind(&got[2]), got[2].id()), ("field", 3));
}

#[test]
fn reserved_holds_an_id_open() {
    let fields = [field("a", 1, 0), field("c", 3, 2)];
    let reserved = [Slot {
        ordinal: 1,
        number: 2,
    }];
    let got = plan_slots(&fields, &reserved, &[]);
    assert_eq!(got.len(), 3);
    assert_eq!((kind(&got[1]), got[1].id()), ("placeholder", 1));
    assert_eq!(got[2].id(), 2);
    let Planned::Placeholder { why, .. } = &got[1] else {
        panic!("not a placeholder");
    };
    assert!(
        !why.is_empty(),
        "an unexplained slot would show in the schema"
    );
    assert_eq!(why, "proto field 2 was removed and reserved");
}

#[test]
fn skipped_field_still_consumes_its_id() {
    let mut skipped = field("b", 2, 1);
    skipped.skip = true;
    let fields = [field("a", 1, 0), skipped, field("c", 3, 2)];
    let got = plan_slots(&fields, &[], &[]);
    assert_eq!(kind(&got[1]), "placeholder");
    assert_eq!(got[2].id(), 2);
    let Planned::Placeholder { why, .. } = &got[1] else {
        panic!("not a placeholder");
    };
    assert_eq!(
        why,
        "\"b\" is excluded by (buffers.v1.field).skip, and its slot stays spoken for"
    );
}

#[test]
fn arms_interleaved_with_plain_fields() {
    // The union lands at its first arm's position; later arms add nothing.
    let (mut x, mut y) = (field("x", 2, 1), field("y", 4, 3));
    let one = oneof("p", "MP", &mut [&mut x, &mut y]);
    let fields = [field("a", 1, 0), x, field("b", 3, 2), y];
    let oneofs = [one];
    let got = plan_slots(&fields, &[], &oneofs);
    assert_eq!(got.len(), 3, "a, union, b");
    assert_eq!((kind(&got[1]), got[1].id()), ("union", 2));
    let Planned::Field { field: b, id } = &got[2] else {
        panic!("slot 2 is not a field");
    };
    assert_eq!(
        (b.name.as_str(), *id),
        ("b", 3),
        "after both of the union's ids"
    );
}

#[test]
fn skipped_oneof_holds_one_id() {
    let mut x = field("x", 2, 1);
    let mut one = oneof("p", "MP", &mut [&mut x]);
    one.skip = true;
    let fields = [field("a", 1, 0), x, field("c", 3, 2)];
    let oneofs = [one];
    let got = plan_slots(&fields, &[], &oneofs);
    assert_eq!(kind(&got[1]), "placeholder");
    // One id, not two: nothing is emitted, so there is no discriminant.
    assert_eq!(got[2].id(), 2);
    let Planned::Placeholder { why, .. } = &got[1] else {
        panic!("not a placeholder");
    };
    assert_eq!(why, "oneof \"p\" is excluded by (buffers.v1.oneof).skip");
}

#[test]
fn union_arms_are_ordered_by_ordinal() {
    // Discriminants are positional: appending an arm is safe, reordering is not.
    let (mut late, mut early) = (field("late", 9, 8), field("early", 2, 1));
    let one = oneof("p", "", &mut [&mut late, &mut early]);
    let fields = [late, early];
    assert_eq!(names(&union_arms(&one, &fields)), ["early", "late"]);
}

#[test]
fn union_arms_skip_excluded() {
    let (mut keep, mut drop) = (field("keep", 2, 1), field("drop", 3, 2));
    let one = oneof("p", "", &mut [&mut keep, &mut drop]);
    drop.skip = true;
    let fields = [keep, drop];
    assert_eq!(names(&union_arms(&one, &fields)), ["keep"]);
}
