//! Asks an installed compiler what version it is, for a listing that reports what
//! a machine has rather than only whether something with the right name is on
//! PATH.
//!
//! The three compilers print different shapes (`flatc version 24.3.25`, `Cap'n
//! Proto version 1.0.2`, `Thrift version 0.24.0`), so the string is reported as
//! given, not parsed. Nothing here compares versions; see `capability` for why
//! asking a binary what it accepts is the check worth making.

use crate::tools::{ERPC, FLATCC, NANOPB, tools};
use std::collections::HashMap;
use std::process::Command;
use std::sync::{Mutex, OnceLock};

/// Returns the version string a target's compiler reports, or "" when the
/// compiler is absent or does not answer. One probe is made per binary.
pub fn version(target: &str) -> String {
    let Some(tool) = tools().get(target) else {
        return String::new();
    };
    static CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    let mut cache = match CACHE.get_or_init(|| Mutex::new(HashMap::new())).lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    if let Some(got) = cache.get(tool.binary) {
        return got.clone();
    }
    let got = match Command::new(tool.binary).arg("--version").output() {
        // One line only: some builds print a banner underneath, and flatcc prints
        // its banner above the version.
        Ok(out) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            text.split('\n')
                .nth(tool.version_line)
                .unwrap_or("")
                .trim()
                .to_string()
        }
        _ => String::new(),
    };
    cache.insert(tool.binary.to_string(), got.clone());
    got
}

/// Lists the targets that have a compiler this crate can drive, in the order they
/// are presented everywhere else rather than alphabetically. flatcc, nanopb and
/// erpcgen are left out: they are optional, and are asked for by their own keys.
pub fn targets() -> Vec<String> {
    let mut out: Vec<String> = tools()
        .keys()
        .filter(|k| ![ERPC, FLATCC, NANOPB].contains(k))
        .map(|k| (*k).to_string())
        .collect();
    let rank = |name: &str| match name {
        "flatbuffers" => 0,
        "capnp" => 1,
        "thrift" => 2,
        _ => 0,
    };
    out.sort_by_key(|name| rank(name));
    out
}
