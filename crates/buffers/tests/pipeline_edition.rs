//! Finding the edition string in the text of a proto.

use buffers::pipeline::edition::{edition_position, literal_at, refusal};

#[test]
fn literals_side_by_side_make_one_value() {
    assert_eq!(
        literal_at("edition = \"2025\";", (1, 11)),
        Some("2025".into())
    );
    assert_eq!(
        literal_at("edition = \"20\"\n  '25';", (1, 11)),
        Some("2025".into())
    );
    assert_eq!(literal_at("edition = 2025;", (1, 11)), None);
    assert_eq!(
        refusal("2026"),
        "edition value \"2026\" not recognized; should be one of [\"2023\"]"
    );
}

#[test]
fn the_position_is_that_of_the_opening_quote() {
    assert_eq!(edition_position("edition = \"2024\";\n"), Some((1, 11)));
    assert_eq!(
        edition_position("// hi\n/* x\n y */ edition = \"2024\";\n"),
        Some((3, 17))
    );
    assert_eq!(edition_position("edition='2024';"), Some((1, 9)));
}

#[test]
fn a_tab_advances_to_the_next_multiple_of_eight() {
    assert_eq!(edition_position("\t edition = \"2024\";"), Some((1, 20)));
}

#[test]
fn text_without_an_edition_statement_has_no_position() {
    assert_eq!(edition_position("syntax = \"proto3\";"), None);
    assert_eq!(edition_position("edition 2024;"), None);
    assert_eq!(edition_position(""), None);
}
