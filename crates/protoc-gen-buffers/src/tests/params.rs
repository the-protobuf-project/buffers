//! One test for each rule of the plugin's own options. The texts are those of
//! the baseline case `badparams`.

use super::{assert_fatal, bare, error, reaches_target, run};

const TARGETS: &str = "capnp, erpc, flatbuffers, nanopb, ros, thrift, wire";

/// The error of a run with this parameter and no file.
fn err_of(param: &str) -> String {
    error(&run(&bare(param)))
}

#[test]
fn target_is_required() {
    let want = format!(
        "required option \"target\" is missing — add opt: [target={TARGETS}] to your buf.gen.yaml plugin entry"
    );
    assert_eq!(err_of(""), want);
    assert_eq!(err_of("lock="), want);
    assert_eq!(err_of("target="), want);
}

#[test]
fn unknown_target_is_quoted_and_case_matters() {
    assert_eq!(
        err_of("target=nosuch"),
        format!("unknown target \"nosuch\" — valid targets: {TARGETS}")
    );
    assert_eq!(
        err_of("target=Capnp"),
        format!("unknown target \"Capnp\" — valid targets: {TARGETS}")
    );
}

#[test]
fn every_target_reaches_the_seam() {
    for t in [
        "capnp",
        "erpc",
        "flatbuffers",
        "nanopb",
        "ros",
        "thrift",
        "wire",
    ] {
        assert!(reaches_target(&bare(&format!("target={t},lock="))), "{t}");
    }
}

#[test]
fn the_last_target_wins() {
    // Which target ran is told by the banner of its files, not by an error, so
    // this holds the order only: a run reaches a target, and an unknown first
    // name is no fault.
    assert!(reaches_target(&bare(
        "target=capnp,target=flatbuffers,lock="
    )));
    assert!(reaches_target(&bare("target=nosuch,target=ros,lock=")));
}

#[test]
fn an_unknown_flag_stops_the_plugin() {
    assert_fatal(&run(&bare("target=capnp,bogus=1")), "no such flag -bogus");
    assert_fatal(&run(&bare("target=capnp,bogus")), "no such flag -bogus");
}

#[test]
fn a_blank_in_a_name_is_part_of_it() {
    assert_fatal(&run(&bare("target=capnp, lock=")), "no such flag - lock");
}

#[test]
fn empty_entries_are_skipped() {
    assert!(reaches_target(&bare("target=capnp,,lock=")));
}

#[test]
fn lang_repeats_and_is_not_checked() {
    for p in [
        "lang=",
        "lang=go,lang=c++",
        "lang=cobol",
        "lang=ts",
        "lang=java",
    ] {
        assert!(
            reaches_target(&bare(&format!("target=capnp,lock=,{p}"))),
            "{p}"
        );
    }
    assert!(reaches_target(&bare("target=flatbuffers,lock=,lang=swift")));
}

#[test]
fn go_module_is_accepted_with_or_without_lang() {
    for p in ["lang=go,go_module=example.com/m", "go_module=example.com/m"] {
        assert!(
            reaches_target(&bare(&format!("target=capnp,lock=,{p}"))),
            "{p}"
        );
    }
}

#[test]
fn the_parameters_of_protogen_are_swallowed() {
    for p in [
        "paths=source_relative",
        "paths=import",
        "module=x",
        "Mfoo=bar",
        "Mprobe/tiny/v1/tiny.proto=example.com/x",
        "annotate_code=true",
        "annotate_code=",
        "annotate_code=false",
        "default_api_level=API_OPAQUE",
        "apilevelMa.proto=API_HYBRID",
    ] {
        assert!(
            reaches_target(&bare(&format!("target=capnp,lock=,{p}"))),
            "{p}"
        );
    }
}
