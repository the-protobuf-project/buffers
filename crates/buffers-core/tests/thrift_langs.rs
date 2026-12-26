//! Port of the Go `languages_test.go` of the Thrift target: the list of
//! generators it offers, and the refusal of a language it does not.

use buffers_core::provenance::Info;
use buffers_core::targets::thrift::langs::{SCHEMA_ONLY, languages};
use buffers_core::targets::{Request, Target};
use std::collections::BTreeSet;
use std::process::Command;

#[path = "model/mod.rs"]
mod model;

/// The generators every supported Thrift has had for years.
const CORE: [&str; 11] = [
    "cpp", "dart", "go", "java", "js", "netstd", "perl", "php", "py", "rb", "rs",
];

/// The declared languages without the schema-only entry.
fn declared() -> BTreeSet<&'static str> {
    languages()
        .iter()
        .copied()
        .filter(|l| *l != SCHEMA_ONLY)
        .collect()
}

#[test]
fn languages_cover_the_core_generators() {
    let declared = declared();
    for want in CORE {
        assert!(declared.contains(want), "{want} is no longer offered");
    }
}

#[test]
fn languages_are_well_formed() {
    let mut seen = BTreeSet::new();
    for lang in languages().iter().filter(|l| **l != SCHEMA_ONLY) {
        assert!(seen.insert(*lang), "{lang} is listed twice");
        let ok = !lang.is_empty()
            && lang
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        assert!(ok, "{lang} is not a thrift generator name");
    }
}

/// The generator names `thrift --help` lists, or none when thrift is not
/// installed or its list cannot be read.
fn installed() -> Option<BTreeSet<String>> {
    let out = Command::new("thrift").arg("--help").output().ok()?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let names: BTreeSet<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix("  ")?.split_once(" (").map(|(n, _)| n))
        .filter(|n| {
            !n.is_empty()
                && n.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        })
        .map(str::to_string)
        .collect();
    (!names.is_empty()).then_some(names)
}

#[test]
fn languages_against_the_installed_thrift_only_report() {
    let Some(have) = installed() else { return };
    let declared = declared();
    let absent: Vec<_> = declared.iter().filter(|l| !have.contains(**l)).collect();
    let extra: Vec<_> = have
        .iter()
        .filter(|l| !declared.contains(l.as_str()))
        .collect();
    eprintln!("listed but absent from this thrift: {absent:?}; also generated: {extra:?}");
}

#[test]
fn a_language_thrift_cannot_emit_is_refused_with_the_list() {
    let schema = model::inline::schema_of(&[(
        "p/p.proto",
        "syntax = \"proto3\";\npackage p;\nmessage M {}\n",
    )]);
    let info = Info::default();
    let ask = |lang: &str| {
        let req = Request {
            schema: &schema,
            info: &info,
            languages: &[],
            go_module: "",
            lang,
        };
        Target::Thrift.render(&req)
    };
    let err = ask("cobol").err().unwrap_or_default();
    let list = languages()[1..].join(", ");
    assert_eq!(
        err,
        format!("thrift cannot emit \"cobol\"; supported: {list}")
    );
    for ok in ["", "schema", "python", "c++", "kotlin"] {
        assert!(ask(ok).is_ok(), "{ok:?} was refused");
    }
}
