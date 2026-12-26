//! The process: the version flag, the arguments, the response and the exit status.

use super::{bare, response, run, stderr};
use crate::run::execute;

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_lone_version_flag_prints_the_version() {
    for f in ["--version", "-version"] {
        let out = execute(&args(&[f]), b"");
        assert_eq!(
            (out.code, out.stdout, out.stderr),
            (0, b"protoc-gen-buffers dev\n".to_vec(), Vec::new())
        );
    }
}

#[test]
fn other_arguments_are_ignored() {
    for a in [&["-"][..], &["--help"], &["--bogus"], &["--version", "x"]] {
        let out = execute(&args(a), &bare(""));
        assert!(
            response(&out)
                .error
                .is_some_and(|e| e.starts_with("required option \"target\"")),
            "{a:?}"
        );
    }
}

#[test]
fn no_stdin_is_an_empty_request() {
    let out = execute(&[], b"");
    assert!(
        response(&out)
            .error
            .is_some_and(|e| e.starts_with("required option \"target\""))
    );
}

#[test]
fn the_response_supports_proto3_optional_and_no_editions() {
    // Also when the run fails, so that protoc says why it failed.
    let r = response(&run(&bare("")));
    assert_eq!(r.supported_features, Some(1));
    assert_eq!((r.minimum_edition, r.maximum_edition), (None, None));
    assert!(r.file.is_empty());
}

#[test]
fn a_request_that_does_not_decode_stops_the_plugin() {
    let out = run(&[0xff, 0xff, 0xff]);
    assert_eq!(out.code, 1);
    assert!(out.stdout.is_empty());
    assert!(stderr(&out).starts_with("protoc-gen-buffers: "));
}

#[test]
fn a_generation_error_is_the_response_with_exit_0() {
    let out = run(&bare("target=capnp,lock=,strict=bogus:error"));
    assert_eq!(out.code, 0);
    assert!(out.stderr.is_empty());
    assert!(
        response(&out)
            .error
            .is_some_and(|e| e.starts_with("strict: unknown rule"))
    );
}
