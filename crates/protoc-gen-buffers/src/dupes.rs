//! Files that share a name, handed back in the response as the Go plugin did.
//!
//! The gap: `kiln_abi::plugin::Gen::write` refuses a second file of the same
//! name and turns the run into an error (kiln issue #120). The Go plugin put
//! both files in the response and left the verdict to the host: protoc refuses
//! the response, buf keeps the first copy and warns, kiln refuses it in its own
//! words. So a run with a duplicate name holds back all its files here, lets
//! `kiln_abi` serve an empty answer, and then puts the held files into that
//! answer. A run without a duplicate never comes here and is untouched.
//!
//! This module goes away when kiln-abi can write two files of one name.

use crate::seam::OutFile;
use kiln_abi::google::protobuf::compiler::{CodeGeneratorResponse, code_generator_response};
use kiln_abi::prost::Message;
use std::cell::RefCell;
use std::collections::HashSet;

thread_local! {
    /// The files of the run in progress that kiln-abi cannot take.
    static HELD: RefCell<Vec<OutFile>> = const { RefCell::new(Vec::new()) };
}

/// Forgets what an earlier run on this thread held.
pub fn reset() {
    HELD.with(|h| h.borrow_mut().clear());
}

/// Returns the files for kiln-abi to write. With no duplicate name that is all
/// of them; with one, the files are held for [`attach`] and none is returned.
pub fn hold(files: Vec<OutFile>) -> Vec<OutFile> {
    let mut seen = HashSet::new();
    if files.iter().all(|f| seen.insert(f.name.as_str())) {
        return files;
    }
    HELD.with(|h| *h.borrow_mut() = files);
    Vec::new()
}

/// Puts the held files, in their order, into an encoded response. Without held
/// files, or when the response carries an error, the bytes come back as they are.
pub fn attach(response: Vec<u8>) -> Result<Vec<u8>, String> {
    let held = HELD.with(|h| std::mem::take(&mut *h.borrow_mut()));
    if held.is_empty() {
        return Ok(response);
    }
    let mut resp = CodeGeneratorResponse::decode(response.as_slice()).map_err(|e| e.to_string())?;
    if resp.error.is_some() {
        return Ok(response);
    }
    resp.file = held
        .into_iter()
        .map(|f| code_generator_response::File {
            name: Some(f.name),
            content: Some(f.content),
            ..Default::default()
        })
        .collect();
    Ok(resp.encode_to_vec())
}
