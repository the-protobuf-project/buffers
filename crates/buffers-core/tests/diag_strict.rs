//! Port of `diag_test.go` and the rest of the severity policy.

use buffers_core::diag::{Diagnostic, Rule, Severity, join_diags, parse_strict, sort_diags};

/// A diagnostic for the tests.
fn diag(rule: Rule, node: &str, message: &str, hint: &str) -> Diagnostic {
    Diagnostic {
        rule,
        node: node.into(),
        message: message.into(),
        hint: hint.into(),
    }
}

#[test]
fn parse_strict_rejects_a_rule_set_twice() {
    let err = parse_strict("ordinal:error,ordinal:warn").unwrap_err();
    assert!(err.contains("ordinal"), "{err}");
    assert_eq!(err, "strict: rule \"ordinal\" is set more than once");
    assert!(parse_strict("ordinal:error,lint:warn").is_ok());
}

#[test]
fn parse_strict_specs() {
    for (spec, ordinal, lint) in [
        ("", Severity::Warn, Severity::Warn),
        (" false ", Severity::Warn, Severity::Warn),
        ("true", Severity::Error, Severity::Error),
        ("ordinal:error", Severity::Error, Severity::Warn),
        (
            " ordinal : error , lint:warn,",
            Severity::Error,
            Severity::Warn,
        ),
    ] {
        let s = parse_strict(spec).unwrap();
        assert_eq!(
            (s.of(Rule::Ordinal), s.of(Rule::Lint)),
            (ordinal, lint),
            "{spec:?}"
        );
    }
}

#[test]
fn parse_strict_error_texts() {
    let valid = "valid rules: layout, lint, ordinal, target";
    for (spec, want) in [
        (
            "ordnial:error",
            format!("strict: unknown rule \"ordnial\" ({valid})"),
        ),
        (
            "ordinal",
            format!("strict: \"ordinal\" is not \"rule:severity\" ({valid})"),
        ),
        (
            "ordinal:fatal",
            "strict: \"fatal\" is not a severity for rule \"ordinal\" (valid: error, warn)".into(),
        ),
        ("ordinal: error", String::new()),
        ("a:error,b", format!("strict: unknown rule \"a\" ({valid})")),
    ] {
        match parse_strict(spec) {
            Ok(_) => assert!(want.is_empty(), "{spec:?} parsed"),
            Err(e) => assert_eq!(e, want, "{spec:?}"),
        }
    }
}

#[test]
fn partition_splits_by_severity_in_order() {
    let s = parse_strict("ordinal:error").unwrap();
    let ds = vec![
        diag(Rule::Lint, "a", "x", ""),
        diag(Rule::Ordinal, "b", "y", ""),
        diag(Rule::Ordinal, "c", "z", ""),
    ];
    let (errs, warns) = s.partition(ds);
    assert_eq!(
        errs.iter().map(|d| d.node.as_str()).collect::<Vec<_>>(),
        ["b", "c"]
    );
    assert_eq!(warns.len(), 1);
}

#[test]
fn rendering() {
    let d = diag(Rule::Ordinal, "m.f", "bad slot", "fix it");
    assert_eq!(d.to_string(), "ordinal: m.f: bad slot\n    fix: fix it");
    assert_eq!(
        d.render_warning(),
        "warning: ordinal: m.f: bad slot\n    fix: fix it"
    );
    let bare = diag(Rule::Lint, "p", "m", "");
    assert_eq!(bare.render_warning(), "warning: lint: p: m");
    let two = [d, bare];
    assert_eq!(
        join_diags(&two),
        "ordinal: m.f: bad slot\n    fix: fix it\n  - lint: p: m"
    );
}

#[test]
fn sort_is_by_node_then_message_and_stable() {
    let mut ds = vec![
        diag(Rule::Lint, "b", "m", "first"),
        diag(Rule::Lint, "a", "z", ""),
        diag(Rule::Lint, "b", "m", "second"),
        diag(Rule::Lint, "a", "y", ""),
    ];
    sort_diags(&mut ds);
    let order: Vec<(&str, &str, &str)> = ds
        .iter()
        .map(|d| (d.node.as_str(), d.message.as_str(), d.hint.as_str()))
        .collect();
    assert_eq!(
        order,
        [
            ("a", "y", ""),
            ("a", "z", ""),
            ("b", "m", "first"),
            ("b", "m", "second")
        ]
    );
}
