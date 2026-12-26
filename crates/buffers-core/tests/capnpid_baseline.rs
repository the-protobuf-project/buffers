//! The ids recorded in the baseline model dumps, and the derivation itself.

use buffers_core::capnpid::{derive_file_id, derive_type_id, resolve_capnp_id};
use std::fs;
use std::path::Path;

/// Returns the value of `key="..."` or `key=N` in a model line.
fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let at = line.find(&format!(" {key}="))? + key.len() + 2;
    let rest = &line[at..];
    if let Some(q) = rest.strip_prefix('"') {
        return q.split('"').next();
    }
    rest.split(' ').next()
}

/// Returns every id that a `capnp_id: N` option in the case protos resolves to.
fn declared_ids(dir: &Path) -> std::collections::BTreeSet<u64> {
    let mut out = std::collections::BTreeSet::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "proto") {
                let text = fs::read_to_string(&p).unwrap_or_default();
                for part in text.split("capnp_id:").skip(1) {
                    let digits: String = part
                        .trim_start()
                        .chars()
                        .take_while(char::is_ascii_digit)
                        .collect();
                    if let Ok(n) = digits.parse::<i64>() {
                        out.insert(resolve_capnp_id(n, || 0));
                    }
                }
            }
        }
    }
    out
}

#[test]
fn recorded_ids_are_derived() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/_baseline/model");
    let declared = declared_ids(&dir.join("../cases"));
    let (mut files, mut types, mut pinned) = (0, 0, 0);
    let mut names = std::collections::BTreeSet::new();
    for e in fs::read_dir(dir).unwrap() {
        let Ok(text) = fs::read_to_string(e.unwrap().path()) else {
            continue;
        };
        for l in text.lines() {
            let (kind, key, got) = if l.starts_with("file path=") {
                ("file", "path", derive_file_id as fn(&str) -> u64)
            } else if l.starts_with("message node=") {
                ("message", "node", derive_type_id as fn(&str) -> u64)
            } else {
                continue;
            };
            let (Some(name), Some(id)) = (field(l, key), field(l, "capnp_id")) else {
                continue;
            };
            if !names.insert(format!("{kind} {name}")) {
                continue;
            }
            if got(name).to_string() != id {
                // A declared capnp_id in the case protos replaces the derived id.
                let id: u64 = id.parse().unwrap();
                assert!(
                    declared.contains(&id),
                    "{kind} {name}: {id} is neither derived nor declared"
                );
                pinned += 1;
                continue;
            }
            if kind == "file" {
                files += 1
            } else {
                types += 1
            }
        }
    }
    assert!(files >= 10 && types >= 20, "files {files}, types {types}");
    assert!(pinned >= 1, "no declared id seen");
    println!("files {files}, types {types}, declared {pinned}");
}

#[test]
fn derived_ids_carry_the_high_bit_and_two_domains() {
    assert!(derive_file_id("a.proto") >= 1 << 63);
    assert!(derive_type_id("a.B") >= 1 << 63);
    assert_ne!(derive_file_id("sensors.v1"), derive_type_id("sensors.v1"));
}

#[test]
fn declared_override_wins_and_zero_is_unset() {
    assert_eq!(resolve_capnp_id(0, || 7), 7);
    let declared = 0xabcd_ef01_2345_6789_u64 as i64;
    assert_eq!(resolve_capnp_id(declared, || 7), 0xabcd_ef01_2345_6789);
    assert_eq!(resolve_capnp_id(5, || 7), 5 | 1 << 63);
}
