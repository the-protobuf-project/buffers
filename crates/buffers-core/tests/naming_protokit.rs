//! The protokit naming test tables, run against the helpers the buffers code
//! calls. They prove that `kiln_abi::naming` gives what protokit gives.

use buffers_core::naming::{go_file_name, pascal_go, snake_case, unique};
use std::collections::HashSet;

#[test]
fn pascal_go_table() {
    for (i, w) in [
        ("author_id", "AuthorID"),
        ("isbn", "ISBN"),
        ("display_name", "DisplayName"),
        ("api_url", "APIURL"),
        ("uuid", "UUID"),
        ("pololu_12", "Pololu12"),
        ("name", "Name"),
    ] {
        assert_eq!(pascal_go(i), w, "pascal_go({i:?})");
    }
}

#[test]
fn snake_case_table() {
    for (i, w) in [
        ("Book", "book"),
        ("BookAuthor", "book_author"),
        ("AuthorID", "author_id"),
        ("HTTPServer", "http_server"),
        ("ISBN", "isbn"),
        ("DisplayName", "display_name"),
        ("shelves", "shelves"),
    ] {
        assert_eq!(snake_case(i), w, "snake_case({i:?})");
    }
}

#[test]
fn go_file_name_table() {
    let mut used = HashSet::new();
    for (name, guard, want) in [
        ("VenueKind", "enum", "venue_kind.go"),
        ("Kind", "enum", "kind.go"),
        ("PropertyUnits", "schema", "property_units.go"),
        ("FooWindows", "enum", "foo_windows_enum.go"),
        ("Test", "schema", "test_schema.go"),
        ("BarLinux", "", "bar_linux.go"),
    ] {
        assert_eq!(go_file_name(name, guard, &mut used), want, "{name}");
    }
}

#[test]
fn go_file_name_dedup() {
    let mut used = HashSet::new();
    assert_eq!(go_file_name("Order", "schema", &mut used), "order.go");
    assert_eq!(go_file_name("Order", "schema", &mut used), "order2.go");
}

#[test]
fn unique_numbers_from_two() {
    let mut used = HashSet::new();
    for want in ["name", "name2", "name3"] {
        assert_eq!(unique("name", &mut used), want);
    }
    let mut used2: HashSet<String> = ["x".to_owned()].into();
    assert_eq!(unique("x", &mut used2), "x2");
}

#[test]
fn edge_cases_follow_the_go_code() {
    assert_eq!(pascal_go(""), "");
    assert_eq!(pascal_go("a__b"), "AB");
    assert_eq!(pascal_go("_x"), "X");
    assert_eq!(pascal_go("ID_url"), "IDURL");
    assert_eq!(snake_case(""), "");
    assert_eq!(snake_case("aB"), "a_b");
    assert_eq!(snake_case("IMUReading"), "imu_reading");
    let mut used = HashSet::new();
    assert_eq!(go_file_name("Linux", "enum", &mut used), "linux_enum.go");
}
