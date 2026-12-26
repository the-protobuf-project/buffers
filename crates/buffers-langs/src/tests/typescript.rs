//! The layout rules TypeScript needs on both toolchains, and the one place it
//! does not work.

use super::support::strings;
use crate::generators::{CAPNP_GENERATORS, CAPNP_SPELLING_ALIASES, FLATC_FLAGS};
use crate::tables::{get, has};
use crate::{Group, Nesting, capnp_languages, capnp_typescript_nested_imports, nesting_of, plan};

/// The two-directory shape the doubling shows up in.
fn ts_groups() -> Vec<Group> {
    vec![
        Group {
            dir: "sensors/v1".into(),
            files: strings(&["sensors/v1/sensors.fbs"]),
            namespace: "sensors.v1".into(),
            ..Group::default()
        },
        Group {
            dir: "buffers".into(),
            files: strings(&["buffers/wellknown.fbs"]),
            namespace: "buffers.wellknown".into(),
            ..Group::default()
        },
    ]
}

/// Regression guard for the doubled path: flatc --ts writes sensors/v1/sensor.ts
/// on its own, so adding the group directory would break its imports.
#[test]
fn type_script_nests_by_namespace_on_both_toolchains() {
    for target in ["flatbuffers", "capnp"] {
        for lang in ["ts", "typescript"] {
            assert_eq!(
                nesting_of(target, lang),
                Nesting::NestByNamespace,
                "{target}/{lang}"
            );
            for req in plan(target, lang, "schema", "out", &ts_groups()) {
                assert_eq!(
                    req.out_dir, "out",
                    "{target}/{lang}: OutDir = {:?}, want out",
                    req.out_dir
                );
            }
        }
    }
}

/// --keep-prefix rewrites C++ include statements and means nothing for ts.
#[test]
fn type_script_takes_no_include_prefix() {
    for req in plan("flatbuffers", "ts", "schema", "out", &ts_groups()) {
        assert!(
            !req.flags.iter().any(|f| f == "--keep-prefix"),
            "ts flags {:?} carry --keep-prefix",
            req.flags
        );
    }
}

/// The two spellings stay in step on both toolchains.
#[test]
fn both_type_script_spellings_reach_a_generator() {
    for lang in ["ts", "typescript"] {
        assert!(has(FLATC_FLAGS, lang), "flatcFlags has no {lang:?}");
        assert!(
            has(CAPNP_GENERATORS, lang),
            "capnpGenerators has no {lang:?}"
        );
    }
    assert_eq!(get(FLATC_FLAGS, "ts"), get(FLATC_FLAGS, "typescript"));
    assert_eq!(
        get(CAPNP_GENERATORS, "ts"),
        get(CAPNP_GENERATORS, "typescript")
    );
}

/// The listing names one binary to install per row, so a generator under two
/// spellings must not read as two things to get; two languages sharing one
/// generator (kotlin and java) stay.
#[test]
fn capnp_languages_lists_each_spelling_once() {
    let listed = capnp_languages();
    for lang in &listed {
        assert!(
            !CAPNP_SPELLING_ALIASES.contains(&lang.as_str()),
            "{lang:?} is an alias spelling"
        );
    }
    for (lang, _) in CAPNP_GENERATORS {
        if !CAPNP_SPELLING_ALIASES.contains(lang) {
            assert!(
                listed.iter().any(|l| l == lang),
                "{lang:?} is missing from capnp_languages()"
            );
        }
    }
    assert!(
        listed.iter().any(|l| l == "ts"),
        "ts is missing from capnp_languages()"
    );
    assert_eq!(
        listed,
        strings(&["c++", "csharp", "go", "java", "kotlin", "rust", "ts"])
    );
}

/// The warning fires only when a capnp TypeScript schema sits below the root.
#[test]
fn capnp_type_script_nested_imports_fires_only_when_nested() {
    let root = vec![Group {
        dir: String::new(),
        files: strings(&["sensors.capnp"]),
        ..Group::default()
    }];
    let empty = vec![Group {
        dir: "sensors/v1".into(),
        ..Group::default()
    }];
    let nested = ts_groups();
    let cases: [(&str, &str, &[Group], bool); 6] = [
        ("capnp", "ts", &nested, true),
        ("capnp", "typescript", &nested, true),
        // A single-directory schema works: the two roots coincide.
        ("capnp", "ts", &root, false),
        // An empty group names no files and generates nothing to break.
        ("capnp", "ts", &empty, false),
        // flatc resolves its own TypeScript imports once the tree is not doubled.
        ("flatbuffers", "ts", &nested, false),
        // Other capnp languages are unaffected.
        ("capnp", "go", &nested, false),
    ];
    for (target, lang, groups, want) in cases {
        let got = capnp_typescript_nested_imports(target, lang, groups);
        assert_eq!(got, want, "({target:?}, {lang:?}, {} groups)", groups.len());
    }
}
