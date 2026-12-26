//! Several runs on one ledger, each with one package, as buf starts them. They
//! need kiln: set KILN, or put it on PATH.

use super::{Tmp, response, run};
use buffers_core::ledger::load_lock;
use kiln_abi::plugintest::request_with;
use std::path::{Path, PathBuf};

/// The request for one package with these messages.
fn request(tmp: &Tmp, package: &str, messages: &[&str], lock: &str) -> Vec<u8> {
    let root = PathBuf::from(tmp.at(&format!("{package}-{}", messages.len())));
    let dir = root.join(package).join("v1");
    std::fs::create_dir_all(&dir).unwrap_or_default();
    let mut text = format!(
        "syntax = \"proto3\";\npackage {package}.v1;\noption go_package = \"example.com/{package};{package}\";\n"
    );
    for m in messages {
        text.push_str(&format!("message {m} {{ string x = 1; }}\n"));
    }
    std::fs::write(dir.join("m.proto"), text).unwrap_or_default();
    request_with(root, &format!("target=capnp,lock={lock}"), None::<&Path>)
}

/// The messages of the ledger.
fn recorded(lock: &str) -> Vec<String> {
    let l = load_lock(lock).unwrap_or_else(|e| panic!("{e}"));
    l.messages.into_iter().map(|m| m.node).collect()
}

#[test]
fn runs_at_the_same_time_keep_the_slots_of_each_other() {
    let tmp = Tmp::new();
    let lock = tmp.at("buffers.lock");
    let names = ["a", "b", "c", "d", "e", "f"];
    let requests: Vec<Vec<u8>> = names
        .iter()
        .map(|p| request(&tmp, p, &["M"], &lock))
        .collect();
    for _ in 0..5 {
        std::thread::scope(|s| {
            for r in &requests {
                s.spawn(|| assert_eq!(response(&run(r)).error, None));
            }
        });
        let want: Vec<String> = names.iter().map(|p| format!("{p}.v1.M")).collect();
        assert_eq!(recorded(&lock), want);
        std::fs::remove_file(&lock).unwrap_or_default();
    }
}

#[test]
fn a_message_deleted_from_its_package_leaves_the_ledger() {
    let tmp = Tmp::new();
    let lock = tmp.at("buffers.lock");
    for (package, messages) in [("a", &["Gone", "M"][..]), ("b", &["M"]), ("a", &["M"])] {
        assert_eq!(
            response(&run(&request(&tmp, package, messages, &lock))).error,
            None
        );
    }
    assert_eq!(recorded(&lock), ["a.v1.M", "b.v1.M"]);
}
