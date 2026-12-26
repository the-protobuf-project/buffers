//! A ledger path whose parent is a file. Go said `not a directory`, and the
//! command line and the plugin say it now in the same words. The lines were
//! measured on the old binary.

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

const X: &str = "syntax = \"proto3\";\npackage x.v1;\noption go_package = \"example.com/x\";\nmessage X { string s = 1; }\n";

/// A config whose ledger is below a file.
const CONFIG: &str = "version: v1\nproto:\n  paths: [proto]\nout: out\nlock: afile/buffers.lock\ngenerate:\n  - target: capnp\n";

#[test]
fn generate_reads_the_ledger_and_says_not_a_directory() {
    let (out, err, code, dir) = go(
        &[("proto/x.proto", X), ("afile", "hi")],
        CONFIG,
        &["generate"],
    );
    assert_eq!((out.as_str(), code), ("", 1));
    assert_eq!(
        err,
        "Error: read @/afile/buffers.lock: open @/afile/buffers.lock: not a directory\n"
    );
    assert!(!dir.path().join("out").exists());
}

#[test]
fn verify_says_not_a_directory() {
    let (out, err, code, _dir) = go(
        &[("proto/x.proto", X), ("afile", "hi")],
        CONFIG,
        &["verify"],
    );
    assert_eq!((out.as_str(), code), ("", 1));
    assert_eq!(err, "Error: open @/afile/buffers.lock: not a directory\n");
}
