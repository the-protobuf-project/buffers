//! The Go import path rules on the command line. The old tool built a plugin
//! request from the protos and ran protogen's rules over it, after making up a
//! `go_package` (the directory of the file) for each generated file without
//! one; a refusal came out as `build plugin request: ` and protogen's text.
//! The texts were measured on the old binary and are those of the baseline
//! cases `gopkg-top`, `gopkg-onedir` and `gopkg-mixed-onedir`.

use buffers::cli::run;
use buffers::pipeline::KilnPipeline;

/// Writes the files and the config under a new directory and runs `buffers ARGS`
/// over it with kiln. The config names its paths relative to its own directory.
/// It returns stdout and stderr with the directory made `@`, the exit code and
/// the directory.
fn go(
    files: &[(&str, &str)],
    config: &str,
    args: &[&str],
) -> (String, String, i32, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let here = dir.path().to_string_lossy().into_owned();
    for (name, text) in files {
        let at = dir.path().join(name);
        std::fs::create_dir_all(at.parent().unwrap_or(dir.path()))
            .unwrap_or_else(|e| panic!("mkdir: {e}"));
        std::fs::write(&at, text).unwrap_or_else(|e| panic!("write: {e}"));
    }
    let cfg = dir.path().join("buffers.yaml");
    std::fs::write(&cfg, config).unwrap_or_else(|e| panic!("config: {e}"));
    let mut argv: Vec<String> = args.iter().map(|a| (*a).to_string()).collect();
    argv.extend(["-c".to_string(), cfg.to_string_lossy().into_owned()]);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&argv, &KilnPipeline::default(), &mut out, &mut err);
    let at = |b: Vec<u8>| String::from_utf8_lossy(&b).replace(&here, "@");
    (at(out), at(err), code, dir)
}

/// A proto of one message, with an optional `go_package`.
fn proto(package: &str, message: &str, go: &str) -> String {
    let option = if go.is_empty() {
        String::new()
    } else {
        format!("option go_package = \"{go}\";\n")
    };
    format!(
        "syntax = \"proto3\";\npackage {package};\n{option}message {message} {{ string s = 1; }}\n"
    )
}

/// A config that generates capnp from every proto under `proto`.
const CONFIG: &str = "version: v1\nproto:\n  paths: [proto]\nout: out\nlock: buffers.lock\ngenerate:\n  - target: capnp\n";

/// What `generate` says, as stderr and code, for these files.
fn refused(files: &[(&str, String)]) -> (String, i32) {
    let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
    let (out, err, code, _dir) = go(&files, CONFIG, &["generate"]);
    assert_eq!(out, "");
    (err, code)
}

/// The refusal protogen words for an import path with no period and no slash.
fn invalid(path: &str, file: &str) -> String {
    format!(
        "Error: build plugin request: invalid Go import path \"{path}\" for \"{file}\"\n\nThe import path must contain at least one period ('.') or forward slash ('/') character.\n\nSee https://protobuf.dev/reference/go/go-generated#package for more information.\n\n"
    )
}

#[test]
fn a_file_at_the_top_is_refused() {
    let top = proto("top", "A", "");
    assert_eq!(
        refused(&[("proto/top.proto", top)]),
        (invalid("top", "top.proto"), 1)
    );
}

#[test]
fn a_file_in_one_directory_is_refused() {
    let all = proto("v1", "A", "");
    assert_eq!(
        refused(&[("proto/v1/all.proto", all)]),
        (invalid("v1", "v1/all.proto"), 1)
    );
}

#[test]
fn the_first_refused_file_is_named() {
    let files = [
        ("proto/v1/a.proto", proto("v1", "A", "")),
        ("proto/v1/b.proto", proto("v1", "B", "example.com/v1")),
    ];
    assert_eq!(refused(&files), (invalid("v1", "v1/a.proto"), 1));
}

#[test]
fn a_file_that_is_only_imported_is_refused_too() {
    let x =
        "syntax = \"proto3\";\npackage a.v1;\nimport \"top.proto\";\nmessage A { top.T t = 1; }\n"
            .to_string();
    let files = [
        ("proto/a/x.proto", x),
        ("proto/top.proto", proto("top", "T", "")),
    ];
    assert_eq!(refused(&files), (invalid("top", "top.proto"), 1));
}

#[test]
fn two_files_of_one_import_path_must_agree_on_the_package_name() {
    let files = [
        ("proto/a.proto", proto("a", "A", "example.com/x;aa")),
        ("proto/b.proto", proto("b", "B", "example.com/x;bb")),
    ];
    let want = "Error: build plugin request: Go package \"example.com/x\" has inconsistent names aa (a.proto) and bb (b.proto)\n";
    assert_eq!(refused(&files), (want.to_string(), 1));
}

#[test]
fn a_directory_with_a_slash_is_a_valid_made_up_path() {
    let x = proto("a.b.v1", "A", "");
    let (out, err, code, dir) = go(&[("proto/a/b/v1/x.proto", &x)], CONFIG, &["generate"]);
    assert_eq!((err.as_str(), code), ("", 0));
    assert_eq!(out, "capnp        -> @/out/capnp (1 files)\n");
    assert!(dir.path().join("out/capnp/a/b/v1/x.capnp").is_file());
}

#[test]
fn verify_refuses_after_it_has_found_the_ledger() {
    let top = proto("top", "A", "");
    let (out, err, code, _dir) = go(
        &[("proto/top.proto", &top), ("buffers.lock", "version: 1\n")],
        CONFIG,
        &["verify"],
    );
    assert_eq!((out.as_str(), code), ("", 1));
    assert_eq!(err, invalid("top", "top.proto"));
}
