//! The parameters that protogen reads, and the severity spec, with the texts
//! of the baseline cases `badparams` and `strict`.

use super::{assert_fatal, at_seam, bare, error, run};

/// The error of a run with this parameter and no file.
fn err_of(param: &str) -> String {
    error(&run(&bare(param)))
}

#[test]
fn protogen_refuses_what_it_cannot_read() {
    let f = |p: &str, want: &str| assert_fatal(&run(&bare(&format!("target=capnp,{p}"))), want);
    f(
        "paths=other",
        "unknown path type \"other\": want \"import\" or \"source_relative\"",
    );
    f(
        "annotate_code=maybe",
        "bad value for parameter \"annotate_code\": want \"true\" or \"false\"",
    );
    let level = "want \"API_OPEN\", \"API_HYBRID\" or \"API_OPAQUE\"";
    f(
        "default_api_level=X",
        &format!("unknown API level \"X\" for parameter \"default_api_level\": {level}"),
    );
    f(
        "apilevelMa.proto=X",
        &format!("unknown API level \"X\" for parameter \"apilevelMa.proto\": {level}"),
    );
    f(
        "module=m,paths=source_relative",
        "cannot use module= with paths=source_relative",
    );
}

#[test]
fn module_may_follow_a_later_import_paths() {
    // The last paths= decides, so the two do not conflict here.
    assert_eq!(
        err_of("target=capnp,lock=,paths=source_relative,module=m,paths=import"),
        at_seam("capnp")
    );
}

#[test]
fn strict_texts() {
    let rules = "valid rules: layout, lint, ordinal, target";
    let t = |s: &str| err_of(&format!("target=capnp,lock=,strict={s}"));
    assert_eq!(
        t("bogus:error"),
        format!("strict: unknown rule \"bogus\" ({rules})")
    );
    assert_eq!(
        t("ordinal:fatal"),
        "strict: \"fatal\" is not a severity for rule \"ordinal\" (valid: error, warn)"
    );
    assert_eq!(
        t("ordinal"),
        format!("strict: \"ordinal\" is not \"rule:severity\" ({rules})")
    );
    assert_eq!(
        t("ordinal:error;target:error"),
        "strict: \"error;target:error\" is not a severity for rule \"ordinal\" (valid: error, warn)"
    );
}

#[test]
fn a_comma_in_strict_starts_a_new_entry() {
    assert_fatal(
        &run(&bare("target=capnp,strict=ordinal:error,target:error")),
        "no such flag -target:error",
    );
    assert_fatal(
        &run(&bare("target=capnp,strict=ordinal:warn,target:warn")),
        "no such flag -target:warn",
    );
}

#[test]
fn strict_specs_that_are_good() {
    for s in [
        "",
        "true",
        "false",
        "ordinal:error",
        "layout:warn",
        "lint:error",
        "ordinal:warn",
    ] {
        assert_eq!(
            err_of(&format!("target=capnp,lock=,strict={s}")),
            "target capnp is not implemented yet",
            "{s}"
        );
    }
}
