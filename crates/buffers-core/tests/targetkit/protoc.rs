//! What protoc shows of a plugin's run, as the baseline recorded it.
//!
//! The baseline hosts of these runs are protoc. protoc starts the plugin, lets
//! its stderr through, and then adds its own words: it names the plugin when it
//! fails, shows the error of the response behind `--buffers_out: `, refuses an
//! editions file of a plugin that declares no editions, and refuses a response
//! that names one file twice. Only after all that does it write the files.

use crate::run::Outcome;
use kiln_abi::google::protobuf::compiler::{CodeGeneratorRequest, CodeGeneratorResponse};
use kiln_abi::prost::Message;
use std::collections::HashSet;

/// What a run looks like from outside.
#[derive(Debug, Default)]
pub struct Shown {
    /// The exit status of protoc.
    pub exit: i32,
    /// What protoc printed on stderr.
    pub stderr: String,
    /// The files protoc writes, in the order of the response.
    pub files: Vec<(String, String)>,
}

/// The words protoc has for a file of an edition when the plugin declares none.
const EDITIONS: &str = ": is an editions file, but code generator protoc-gen-buffers hasn't been updated to support editions yet.  Please ask the owner of this code generator to add support or switch back to proto2/proto3.\n\nSee https://protobuf.dev/editions/overview/ for more information.";

/// The first file to generate that is in an edition, when there is one.
fn edition_file(request: &[u8]) -> Option<String> {
    let req = CodeGeneratorRequest::decode(request).unwrap_or_else(|e| panic!("request: {e}"));
    req.proto_file
        .iter()
        .find(|f| req.file_to_generate.iter().any(|g| g == f.name()) && f.syntax() == "editions")
        .map(|f| f.name().to_string())
}

/// Shows an outcome of the plugin the way protoc does, for the request it ran on.
pub fn show(outcome: &Outcome, request: &[u8]) -> Shown {
    let mut shown = Shown {
        exit: 1,
        stderr: String::from_utf8_lossy(&outcome.stderr).into_owned(),
        files: Vec::new(),
    };
    if outcome.code != 0 {
        let code = outcome.code;
        shown.stderr += &format!("--buffers_out: protoc-gen-buffers: Plugin failed with status code {code}.\n");
        return shown;
    }
    let resp = CodeGeneratorResponse::decode(outcome.stdout.as_slice())
        .unwrap_or_else(|e| panic!("the response of the plugin does not decode: {e}"));
    if let Some(e) = resp.error.filter(|e| !e.is_empty()) {
        shown.stderr += &format!("--buffers_out: {e}\n");
        return shown;
    }
    if let Some(name) = edition_file(request) {
        shown.stderr += &format!("{name}{EDITIONS}--buffers_out: \n");
        return shown;
    }
    let mut seen = HashSet::new();
    for f in resp.file {
        let name = f.name.unwrap_or_default();
        if !seen.insert(name.clone()) {
            shown.stderr += &format!("{name}: Tried to write the same file twice.\n");
            shown.files.clear();
            return shown;
        }
        shown.files.push((name, f.content.unwrap_or_default()));
    }
    shown.exit = 0;
    shown
}
