//! Port of `lock_test.go`, plus the shape of the emitted file.

use buffers_core::ledger::{
    EnumSlots, LOCK_HEADER, LOCK_VERSION, Lock, MessageSlots, MethodEntry, Recorder, ServiceSlots,
    SlotEntry, load_lock, parse_lock,
};

/// A ledger with one message of one field.
fn one_field(ordinal: i32, name: &str) -> Lock {
    let fields = vec![SlotEntry {
        number: 1,
        ordinal,
        name: name.into(),
    }];
    Lock::from_parts(
        1,
        vec![MessageSlots {
            node: "m".into(),
            fields,
        }],
        vec![],
        vec![],
    )
}

#[test]
fn parse_lock_rejects_a_ledger_with_no_version() {
    let data = "messages:\n  - message: m\n    fields:\n      - number: 1\n        ordinal: 0\n";
    let err = parse_lock(data.as_bytes(), "test").unwrap_err();
    assert_eq!(
        err,
        "parse test: ledger version 0 is not supported by this build (expected 1)"
    );
}

#[test]
fn parse_lock_accepts_the_current_version_and_indexes_it() {
    let data = "version: 1\nmessages:\n  - message: m\n    fields:\n      - number: 3\n        ordinal: 7\n";
    let lock = parse_lock(data.as_bytes(), "test").unwrap();
    assert_eq!(lock.field_slots("m").get(&3), Some(&7));
    assert!(lock.field_slots("other").is_empty());
}

#[test]
fn equal_compares_the_records_rather_than_the_cache() {
    // A ledger put together by hand has records but no cache.
    let a = one_field(0, "");
    let b = one_field(4, "");
    assert!(
        !a.equal(&b),
        "two ledgers recording different ordinals compared equal"
    );
    let same = one_field(0, "commentary");
    assert!(a.equal(&same), "Name is commentary and must not count");
}

#[test]
fn equal_covers_enums_and_services() {
    let mut a = Lock::new();
    a.enums.push(EnumSlots {
        node: "e".into(),
        values: vec![SlotEntry {
            number: 1,
            ordinal: 0,
            name: String::new(),
        }],
    });
    a.services.push(ServiceSlots {
        node: "s".into(),
        methods: vec![MethodEntry {
            name: "A".into(),
            ordinal: 0,
        }],
    });
    let mut b = a.clone();
    assert!(a.equal(&b));
    b.services[0].methods[0].ordinal = 1;
    assert!(!a.equal(&b));
    b.services.clear();
    assert!(!a.equal(&b));
}

#[test]
fn a_missing_file_and_an_empty_path_are_an_empty_ledger() {
    assert!(load_lock("").unwrap().messages.is_empty());
    let l = load_lock("/nonexistent-dir-for-buffers/buffers.lock").unwrap();
    assert_eq!(l.version, LOCK_VERSION);
    assert!(l.equal(&Lock::new()));
}

#[test]
fn a_directory_is_a_read_error() {
    let dir = std::env::temp_dir();
    let p = dir.to_string_lossy().to_string();
    let err = load_lock(&p).unwrap_err();
    assert_eq!(err, format!("read {p}: read {p}: is a directory"));
}

#[test]
fn an_empty_ledger_is_the_header_and_a_version() {
    assert_eq!(Lock::new().marshal(), format!("{LOCK_HEADER}version: 1\n"));
    assert_eq!(LOCK_HEADER.lines().count(), 15);
    assert!(LOCK_HEADER.ends_with("from guessing.\n"));
}

#[test]
fn the_emitted_shape() {
    let mut r = Recorder::new();
    let f = |number, ordinal, name: &str| SlotEntry {
        number,
        ordinal,
        name: name.into(),
    };
    r.message("p.M", vec![f(2, 1, "b"), f(1, 0, "")]);
    r.enum_values("p.E", vec![f(0, 0, "E_UNSPECIFIED"), f(1, 1, "y")]);
    r.service(
        "p.S",
        vec![MethodEntry {
            name: "Get".into(),
            ordinal: 0,
        }],
    );
    let want = "version: 1
messages:
  - message: p.M
    fields:
      - number: 1
        ordinal: 0
      - number: 2
        ordinal: 1
        name: b
enums:
  - enum: p.E
    values:
      - number: 0
        ordinal: 0
        name: E_UNSPECIFIED
      - number: 1
        ordinal: 1
        name: \"y\"
services:
  - service: p.S
    methods:
      - name: Get
        ordinal: 0
";
    assert_eq!(r.into_lock().marshal(), format!("{LOCK_HEADER}{want}"));
}

#[test]
fn the_twenty_six_words_are_quoted_and_nothing_else() {
    let mut quoted = Vec::new();
    for w in ["y", "n", "yes", "no", "on", "off", "true", "false", "null"] {
        let title: String = w[..1].to_uppercase() + &w[1..];
        quoted.extend([w.to_string(), title, w.to_uppercase()]);
    }
    quoted.push("~".into());
    quoted.sort();
    quoted.dedup();
    assert_eq!(quoted.len(), 26);
    for w in &quoted {
        let text = one_field(0, w).marshal();
        assert!(
            text.contains(&format!("name: \"{w}\"\n")),
            "{w} was not quoted"
        );
    }
    for w in ["e", "nan", "inf", "yEs", "nOne", "x_y", "A1", "_x"] {
        let text = one_field(0, w).marshal();
        assert!(text.contains(&format!("name: {w}\n")), "{w} was quoted");
    }
}

#[test]
fn an_empty_list_is_written_flow_style() {
    let m = MessageSlots {
        node: "m".into(),
        fields: Vec::new(),
    };
    let l = Lock::from_parts(1, vec![m], vec![], vec![]);
    assert!(l.marshal().ends_with("  - message: m\n    fields: []\n"));
}
