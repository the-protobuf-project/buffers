//! The Go import path rules, on the requests that kiln makes for the protos of
//! testdata. They need kiln: set KILN, or put it on PATH. The texts are those
//! of the baseline cases `gopkg-*`.

use super::{assert_fatal, case, error, response, run};

const DOC: &str =
    "See https://protobuf.dev/reference/go/go-generated#package for more information.\n";
const SEAM: &str = "target capnp is not implemented yet";

/// The text protogen gives for an import path without a period or a slash.
fn invalid(path: &str, file: &str) -> String {
    format!(
        "invalid Go import path \"{path}\" for \"{file}\"\n\nThe import path must contain at least one period ('.') or forward slash ('/') character.\n\n{DOC}"
    )
}

#[test]
fn a_file_at_the_top_gets_its_name_as_path_and_is_refused() {
    let out = run(&case("top", "target=capnp"));
    assert_fatal(&out, &invalid("top", "top.proto"));
}

#[test]
fn a_file_in_one_directory_gets_the_directory_and_is_refused() {
    assert_fatal(
        &run(&case("onedir", "target=capnp")),
        &invalid("v1", "v1/all.proto"),
    );
}

#[test]
fn the_first_refused_file_is_named() {
    assert_fatal(
        &run(&case("mixed", "target=capnp")),
        &invalid("v1", "v1/a.proto"),
    );
}

#[test]
fn the_refusal_comes_before_the_target_is_looked_at() {
    assert_fatal(&run(&case("top", "")), &invalid("top", "top.proto"));
}

#[test]
fn a_mapping_settles_the_refused_file() {
    let req = case("mixed", "target=capnp,lock=,Mv1/a.proto=example.com/mix");
    assert_eq!(error(&run(&req)), SEAM);
}

#[test]
fn a_file_without_go_package_in_a_directory_passes() {
    // Its directory is made up as its import path, and no more than that.
    assert_eq!(error(&run(&case("nodecl", "target=capnp,lock="))), SEAM);
}

#[test]
fn a_declared_go_package_passes() {
    assert_eq!(error(&run(&case("declared", "target=capnp,lock="))), SEAM);
}

#[test]
fn a_mapping_of_the_user_wins_over_the_made_up_one() {
    assert_eq!(
        error(&run(&case(
            "top",
            "target=capnp,lock=,Mtop.proto=example.com/top"
        ))),
        SEAM
    );
    let out = run(&case("top", "target=capnp,lock=,Mtop.proto=nodots"));
    assert_fatal(&out, &invalid("nodots", "top.proto"));
}

#[test]
fn a_mapping_with_only_a_name_keeps_the_made_up_path() {
    // Mtop.proto=;x gives a name and no path: the path of the file is still "top".
    assert_fatal(
        &run(&case("top", "target=capnp,Mtop.proto=;x")),
        &invalid("top", "top.proto"),
    );
}

#[test]
fn files_of_one_path_must_agree_on_the_name() {
    let out = run(&case("inconsistent", "target=capnp"));
    assert_fatal(
        &out,
        "Go package example.com/x has inconsistent names aa (a.proto) and bb (b.proto)",
    );
}

#[test]
fn a_mapping_can_settle_a_disagreement() {
    let param = "target=capnp,lock=,Ma.proto=example.com/x;aa,Mb.proto=example.com/x;aa";
    assert_eq!(error(&run(&case("inconsistent", param))), SEAM);
}

#[test]
fn an_imported_file_without_a_go_package_is_refused() {
    let want = "unable to determine Go import path for \"dep/d.proto\"\n\nPlease specify either:\n\t• a \"go_package\" option in the .proto source file, or\n\t• a \"M\" argument on the command line.\n\n".to_owned() + DOC;
    assert_fatal(&run(&case("dep", "target=capnp")), &want);
    assert_eq!(
        error(&run(&case(
            "dep",
            "target=capnp,lock=,Mdep/d.proto=example.com/dep"
        ))),
        SEAM
    );
}

#[test]
fn well_known_and_googleapis_imports_pass() {
    assert_eq!(error(&run(&case("wkt", "target=capnp,lock="))), SEAM);
    let maps: String = ["author", "book", "library", "shelf"]
        .iter()
        .map(|f| format!(",M{f}.proto=example.com/lib"))
        .collect();
    let out = run(&case("library", &format!("target=capnp,lock={maps}")));
    // proto2, proto3 and two editions: the plugin itself refuses none.
    assert_eq!(error(&out), SEAM);
}

#[test]
fn editions_are_left_to_the_caller_to_refuse() {
    let maps: String = ["author", "book", "library", "shelf"]
        .iter()
        .map(|f| format!(",M{f}.proto=example.com/lib"))
        .collect();
    let r = response(&run(&case("library", &format!("target=capnp,lock={maps}"))));
    assert_eq!(r.supported_features, Some(1));
    assert_eq!((r.minimum_edition, r.maximum_edition), (None, None));
}

#[test]
fn the_library_without_mappings_is_refused() {
    let out = run(&case("library", "target=capnp"));
    assert_eq!(out.code, 1);
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .starts_with("protoc-gen-buffers: invalid Go import path \"author\"")
    );
}
