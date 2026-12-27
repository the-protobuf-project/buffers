//! Tests of the plugin shell. What the tests share is here.

mod cases;
mod dupes;
mod gopkg;
mod header;
mod lock;
mod openenum;
mod params;
mod process;
mod protogen;
mod report;
mod sharedlock;

use crate::run::{Outcome, execute};
use kiln_abi::google::protobuf::compiler::{CodeGeneratorRequest, CodeGeneratorResponse};
use kiln_abi::plugintest;
use kiln_abi::prost::Message;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Returns the request of a plugin run with no file to generate.
pub fn bare(param: &str) -> Vec<u8> {
    CodeGeneratorRequest {
        parameter: Some(param.into()),
        ..Default::default()
    }
    .encode_to_vec()
}

/// The path of a file or directory of this crate. Cargo runs a test in the crate,
/// where it is the path itself; Bazel runs it in the root of the runfiles, and
/// sets BUFFERS_CRATE_DIR to the crate's directory below that root.
pub fn here(rel: &str) -> PathBuf {
    match option_env!("BUFFERS_CRATE_DIR") {
        Some(dir) => Path::new(dir).join(rel),
        None => PathBuf::from(rel),
    }
}

/// Returns the request that kiln makes for the protos of a fixture,
/// every one a file to generate.
pub fn case(name: &str, param: &str) -> Vec<u8> {
    let dir = here("fixtures").join(name);
    let imports = Some(dir.join("imports")).filter(|d| d.is_dir());
    plugintest::request_with(dir.join("proto"), param, imports)
}

/// Runs the plugin on a request and says whether the run got as far as asking a
/// target to render. What the target answered is its own business and not
/// looked at, so these tests hold whatever the targets do.
pub fn reaches_target(req: &[u8]) -> bool {
    crate::seam::take_rendered();
    run(req);
    crate::seam::take_rendered()
}

/// Runs the plugin on a request, without arguments.
pub fn run(req: &[u8]) -> Outcome {
    execute(&[], req)
}

/// Decodes the response of a run that exited with 0.
pub fn response(out: &Outcome) -> CodeGeneratorResponse {
    assert_eq!(
        out.code,
        0,
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    CodeGeneratorResponse::decode(out.stdout.as_slice()).unwrap_or_default()
}

/// Returns the error of the response of a run that exited with 0.
pub fn error(out: &Outcome) -> String {
    response(out).error.unwrap_or_default()
}

/// What stderr holds.
pub fn stderr(out: &Outcome) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// Asserts that a run stopped before an answer, as protoc-gen-go does: exit
/// status 1, nothing on stdout, and this line on stderr.
#[track_caller]
pub fn assert_fatal(out: &Outcome, text: &str) {
    assert_eq!(out.code, 1, "stderr: {}", stderr(out));
    assert!(out.stdout.is_empty());
    assert_eq!(stderr(out), format!("protoc-gen-buffers: {text}\n"));
}

/// A directory that is removed when it goes out of use.
pub struct Tmp(PathBuf);

impl Tmp {
    /// Makes a new empty directory.
    pub fn new() -> Tmp {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let n = COUNT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("pgb-test-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap_or_default();
        Tmp(dir)
    }

    /// Returns the path of a name inside it, as text.
    pub fn at(&self, name: &str) -> String {
        self.0.join(name).display().to_string()
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap_or_default();
    }
}
