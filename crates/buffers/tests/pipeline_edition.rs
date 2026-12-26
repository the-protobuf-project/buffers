//! Finding the edition string in the text of a proto.

use buffers::pipeline::edition::edition_position;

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
