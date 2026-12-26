//! The integer forms yaml.v3 accepts for `number:` and the ones it refuses, with
//! the error text it gives. The expectations were recorded from the Go decoder
//! (gopkg.in/yaml.v3 with KnownFields) on the same inputs.

use buffers_core::ledger::parse_lock;

/// What a `number:` value reads as: the number, or Go's error without the wrapper.
type Want = Result<i32, &'static str>;

/// Reads `number: SRC` the way a ledger carries it.
fn number(src: &str) -> Result<i32, String> {
    let doc = format!(
        "version: 1\nmessages:\n  - message: m\n    fields:\n      - number: {src}\n        ordinal: 0\n"
    );
    let lock = parse_lock(doc.as_bytes(), "P")?;
    Ok(lock.messages[0].fields[0].number)
}

/// Every form probed, in the order of the probe.
const ROWS: &[(&str, Want)] = &[
    ("0777", Ok(511)),
    ("1_000", Ok(1000)),
    ("+3", Ok(3)),
    ("0b11", Ok(3)),
    ("0x1F", Ok(31)),
    ("0o17", Ok(15)),
    ("1e3", Ok(1000)),
    ("5.0", Ok(5)),
    ("5.5", Ok(5)),
    (
        "' 5'",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!str ` 5` into int32"),
    ),
    (
        "\"5\"",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!str `5` into int32"),
    ),
    (
        "'5'",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!str `5` into int32"),
    ),
    (
        "2147483648",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!int `2147483648` into int32"),
    ),
    ("-2147483648", Ok(-2147483648)),
    (
        ".inf",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!float `.inf` into int32"),
    ),
    ("1.", Ok(1)),
    (
        "0x",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!str `0x` into int32"),
    ),
    (
        "0b2",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!str `0b2` into int32"),
    ),
    (
        "-.inf",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!float `-.inf` into int32"),
    ),
    (
        ".nan",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!float `.nan` into int32"),
    ),
    ("~", Ok(0)),
    ("null", Ok(0)),
    (
        "''",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!str `` into int32"),
    ),
    (
        "true",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!bool `true` into int32"),
    ),
    (
        "yes",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!str `yes` into int32"),
    ),
    (
        "[1]",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!seq into int32"),
    ),
    (
        "{a: 1}",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!map into int32"),
    ),
    ("0X1F", Ok(31)),
    ("0O17", Ok(15)),
    ("0B11", Ok(3)),
    (
        "_1",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!str `_1` into int32"),
    ),
    ("-0", Ok(0)),
    ("00", Ok(0)),
    ("0.5e1", Ok(5)),
    ("!!int 5", Ok(5)),
    (
        "!!str 5",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!str `5` into int32"),
    ),
    ("!!float 5", Ok(5)),
    ("&a 5", Ok(5)),
    (
        "1:30",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!str `1:30` into int32"),
    ),
    (
        "0o8",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!str `0o8` into int32"),
    ),
    ("-1_0", Ok(-10)),
    ("+0x10", Ok(16)),
    (
        "9223372036854775807",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!int `9223372...` into int32"),
    ),
    (
        "9223372036854775808",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!int `9223372...` into int32"),
    ),
    (
        "4294967296",
        Err("yaml: unmarshal errors:\n  line 5: cannot unmarshal !!int `4294967296` into int32"),
    ),
    ("-0x80000000", Ok(-2147483648)),
];

#[test]
fn every_integer_form_reads_as_go_reads_it() {
    for (src, want) in ROWS {
        let got = number(src);
        let want = want.map_err(|e| format!("parse P: {e}"));
        assert_eq!(got, want, "number: {src}");
    }
}

/// Known differences from Go: yaml.v3 reads these as integers, this port refuses them.
///
/// Go (gopkg.in/yaml.v3 v3.0.1, same probe as above) returns, with no error:
/// `08` reads as 8, `1__0` reads as 10, and `1_` reads as 1.
/// The assertions below state what this port does today, which is to refuse.
#[test]
fn known_difference_go_accepts_these_ints() {
    for src in ["08", "1__0", "1_"] {
        assert!(number(src).is_err(), "number: {src}");
    }
}

#[test]
fn a_ledger_version_reads_the_same_way() {
    for (src, version) in [("1.0", 1), ("0x1", 1), ("1e0", 1), ("1.9", 1), ("0b1", 1)] {
        let doc = format!("version: {src}\n");
        assert_eq!(
            parse_lock(doc.as_bytes(), "P").unwrap().version,
            version,
            "{src}"
        );
    }
    let doc = "version: \"1\"\n";
    assert_eq!(
        parse_lock(doc.as_bytes(), "P").unwrap_err(),
        "parse P: yaml: unmarshal errors:\n  line 1: cannot unmarshal !!str `1` into int"
    );
}
