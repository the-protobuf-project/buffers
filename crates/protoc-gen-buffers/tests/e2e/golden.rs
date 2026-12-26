//! The example protos through every target, against the recorded files.
//!
//! The goldens are the files of the Go tests, used as they are and compared
//! below their header. A second run must write the same bytes, which catches a
//! map that is ranged into output.

use crate::compare::compare;
use crate::harness::{render, repo_root};

/// One target against its golden directory.
fn golden(target: &str) {
    let dir = repo_root()
        .join("plugin/factory/registry/testdata/golden")
        .join(target);
    let problems = compare(&dir, &render(target));
    assert!(problems.is_empty(), "{target}:\n{}", problems.join("\n"));
}

/// Two renders of one target must agree, file by file.
fn determinism(target: &str) {
    let (first, second) = (render(target), render(target));
    assert_eq!(
        first.len(),
        second.len(),
        "two runs produced a different number of files"
    );
    for (path, a) in &first {
        match second.get(path) {
            None => panic!("{path}: present in the first run, absent in the second"),
            Some(b) => assert!(a == b, "{path}: two renders of one schema differ"),
        }
    }
}

/// One test per target for each check.
macro_rules! per_target {
    ($($name:ident: $target:literal),*) => {
        $(mod $name {
            #[test]
            fn golden() {
                super::golden($target);
            }

            #[test]
            fn determinism() {
                super::determinism($target);
            }
        })*
    };
}

per_target!(capnp: "capnp", flatbuffers: "flatbuffers", ros: "ros", thrift: "thrift", wire: "wire");
