//! The ledger reader against yaml.v3's behaviour table: what is accepted, what is
//! refused, and the text of the refusals the reader can word as Go does. The
//! expectations were recorded from the Go decoder (gopkg.in/yaml.v3 with
//! KnownFields) on the same inputs.

use buffers_core::ledger::parse_lock;

/// A message with one field whose number and ordinal are given.
const FIELD: &str =
    "messages:\n  - message: m\n    fields:\n      - number: 1\n        ordinal: 2\n";

/// Reads a ledger and sums it up as `version|number:ordinal:name,...`.
fn read(src: &[u8]) -> Result<String, String> {
    let lock = parse_lock(src, "P")?;
    let fields: Vec<String> = lock
        .messages
        .iter()
        .flat_map(|m| &m.fields)
        .map(|f| format!("{}:{}:{}", f.number, f.ordinal, f.name))
        .collect();
    Ok(format!("{}|{}", lock.version, fields.join(",")))
}

/// Inputs Go accepts, with what it reads.
const ACCEPTED: &[(&str, &[u8], &str)] = &[
    ("version only", b"version: 1\n", "1|"),
    ("float version", b"version: 1.0\n", "1|"),
    ("hex version", b"version: 0x1\n", "1|"),
    ("null list", b"version: 1\nmessages:\n", "1|"),
    ("flow style", b"version: 1\nmessages: [{message: m, fields: [{number: 1, ordinal: 2}]}]\n", "1|1:2:"),
    ("anchor and alias", b"version: 1\nmessages:\n  - &a {message: m, fields: [{number: 1, ordinal: 2}]}\n  - *a\n", "1|1:2:,1:2:"),
    ("only the first document", b"version: 1\n---\nversion: 7\n", "1|"),
    ("CRLF", b"version: 1\r\nmessages: []\r\n", "1|"),
    ("BOM", b"\xEF\xBB\xBFversion: 1\n", "1|"),
    ("hex and octal numbers", b"version: 1\nmessages:\n  - message: m\n    fields:\n      - number: 0x10\n        ordinal: 0o7\n", "1|16:7:"),
    ("negative ordinal", b"version: 1\nmessages:\n  - message: m\n    fields:\n      - number: 1\n        ordinal: -2\n", "1|1:-2:"),
    ("same node twice", b"version: 1\nmessages:\n  - message: m\n    fields:\n      - {number: 1, ordinal: 0}\n  - message: m\n    fields:\n      - {number: 1, ordinal: 5}\n", "1|1:0:,1:5:"),
    ("number as a name", b"version: 1\nmessages:\n  - message: 12\n    fields:\n      - number: 1\n        ordinal: 0\n        name: 5\n", "1|1:0:5"),
];

/// Inputs Go refuses, with its text (after the `parse P: ` wrapper).
const REFUSED: &[(&str, &[u8], &str)] = &[
    ("empty", b"", "EOF"),
    ("blank lines", b"\n\n", "EOF"),
    ("comment only", b"# hi\n", "EOF"),
    ("no version", b"messages: []\n", "ledger version 0 is not supported by this build (expected 1)"),
    ("version 2", b"version: 2\n", "ledger version 2 is not supported by this build (expected 1)"),
    ("quoted version", b"version: \"1\"\n", "yaml: unmarshal errors:\n  line 1: cannot unmarshal !!str `1` into int"),
    ("bool version", b"version: true\n", "yaml: unmarshal errors:\n  line 1: cannot unmarshal !!bool `true` into int"),
    ("unknown key", b"version: 1\nfoo: 1\n", "yaml: unmarshal errors:\n  line 2: field foo not found in type buffers.Lock"),
    ("unknown nested key", b"version: 1\nmessages:\n  - message: m\n    fields:\n      - number: 1\n        ordinal: 0\n        bogus: 3\n", "yaml: unmarshal errors:\n  line 7: field bogus not found in type buffers.SlotEntry"),
    ("repeated key", b"version: 1\nversion: 1\n", "yaml: unmarshal errors:\n  line 2: mapping key \"version\" already defined at line 1"),
    ("text for a number", b"version: 1\nmessages:\n  - message: m\n    fields:\n      - number: x\n        ordinal: 0\n", "yaml: unmarshal errors:\n  line 5: cannot unmarshal !!str `x` into int32"),
    ("number too big", b"version: 1\nmessages:\n  - message: m\n    fields:\n      - number: 3000000000\n        ordinal: 0\n", "yaml: unmarshal errors:\n  line 5: cannot unmarshal !!int `3000000000` into int32"),
];

#[test]
fn what_go_accepts_is_accepted() {
    for (label, src, want) in ACCEPTED {
        assert_eq!(read(src).as_deref(), Ok(*want), "{label}");
    }
    assert!(
        read(FIELD.as_bytes()).is_err(),
        "a ledger needs its version"
    );
}

#[test]
fn what_go_refuses_is_refused_in_its_words() {
    for (label, src, want) in REFUSED {
        assert_eq!(read(src), Err(format!("parse P: {want}")), "{label}");
    }
}

#[test]
fn refusals_that_differ_in_words_still_refuse() {
    // Go's texts: "yaml: line 2: found a tab character that violates indentation",
    // "yaml: line 2: did not find expected node content",
    // "yaml: unmarshal errors:\n  line 1: cannot unmarshal !!str `hello` into buffers.Lock" and
    // "yaml: unmarshal errors:\n  line 3: cannot unmarshal !!map into []buffers.MessageSlots".
    let inputs: [&[u8]; 4] = [
        b"version: 1\n\tmessages: []\n",
        b"version: 1\nmessages: [\n",
        b"hello\n",
        b"version: 1\nmessages:\n  message: m\n",
    ];
    for src in inputs {
        let err = read(src).unwrap_err();
        assert!(err.starts_with("parse P: yaml: "), "{err}");
    }
}
