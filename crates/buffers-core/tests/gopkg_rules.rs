//! The Go import path rules on requests that kiln makes for protos written in
//! the test. The texts are those the old command line printed after "build
//! plugin request: ", measured on its binary.

use buffers_core::gopkg::{Rules, check};
use kiln_abi::plugin::Options;
use kiln_abi::plugintest;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Makes the directory names of the tests apart.
static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// What the rules say of protos written in a test, with these `M` mappings.
fn verdict(protos: &[(&str, &str)], mappings: &[(&str, &str)], rules: Rules) -> Result<(), String> {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("gopkg-{}-{n}", std::process::id()));
    for (name, text) in protos {
        let at = root.join("proto").join(name);
        std::fs::create_dir_all(at.parent().unwrap_or(&root)).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(&at, text).unwrap_or_else(|e| panic!("{e}"));
    }
    let req = plugintest::request_with(root.join("proto"), "", Vec::<&Path>::new());
    let maps: Vec<(String, String)> = mappings
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
    let mut out = Err("the generator did not run".to_string());
    plugintest::generate(&Options::default(), &req, |g| {
        out = check(g, &maps, rules);
        Ok(())
    });
    let _ = std::fs::remove_dir_all(&root);
    out
}

/// The text protogen gives for an import path without a period or a slash.
fn invalid(path: &str, file: &str) -> String {
    format!(
        "invalid Go import path \"{path}\" for \"{file}\"\n\nThe import path must contain at least one period ('.') or forward slash ('/') character.\n\nSee https://protobuf.dev/reference/go/go-generated#package for more information.\n"
    )
}

const TOP: (&str, &str) = (
    "top.proto",
    "syntax = \"proto3\";\npackage top;\nmessage M { string s = 1; }\n",
);
const V1: (&str, &str) = (
    "v1/all.proto",
    "syntax = \"proto3\";\npackage v1;\nmessage M { string s = 1; }\n",
);
const A: (&str, &str) = (
    "v1/a.proto",
    "syntax = \"proto3\";\npackage v1;\nmessage A { string s = 1; }\n",
);
const B: (&str, &str) = (
    "v1/b.proto",
    "syntax = \"proto3\";\npackage v1;\noption go_package = \"example.com/v1\";\nmessage B { string s = 1; }\n",
);
const DEEP: (&str, &str) = (
    "a/b/v1/x.proto",
    "syntax = \"proto3\";\npackage a.b.v1;\nmessage M { string s = 1; }\n",
);

#[test]
fn a_file_at_the_top_is_named_for_itself_and_refused() {
    for rules in [Rules::PLUGIN, Rules::COMMAND] {
        assert_eq!(
            verdict(&[TOP], &[], rules),
            Err(invalid("top", "top.proto"))
        );
    }
}

#[test]
fn a_file_in_one_directory_is_named_for_the_directory_and_refused() {
    for rules in [Rules::PLUGIN, Rules::COMMAND] {
        assert_eq!(
            verdict(&[V1], &[], rules),
            Err(invalid("v1", "v1/all.proto"))
        );
    }
}

#[test]
fn the_first_refused_file_is_named() {
    for rules in [Rules::PLUGIN, Rules::COMMAND] {
        assert_eq!(
            verdict(&[A, B], &[], rules),
            Err(invalid("v1", "v1/a.proto"))
        );
    }
}

#[test]
fn a_directory_with_a_slash_is_enough() {
    assert_eq!(verdict(&[DEEP], &[], Rules::COMMAND), Ok(()));
}

#[test]
fn a_mapping_settles_the_refused_file() {
    let m = [("top.proto", "example.com/top")];
    assert_eq!(verdict(&[TOP], &m, Rules::COMMAND), Ok(()));
}

const X1: (&str, &str) = (
    "a.proto",
    "syntax = \"proto3\";\npackage a;\noption go_package = \"example.com/x;aa\";\nmessage M { string s = 1; }\n",
);
const X2: (&str, &str) = (
    "b.proto",
    "syntax = \"proto3\";\npackage b;\noption go_package = \"example.com/x;bb\";\nmessage B { string s = 1; }\n",
);

#[test]
fn inconsistent_names_are_worded_as_protogen_words_them() {
    // Measured on the old plugin under protoc and under kiln: the import path
    // is quoted, and the exit code is 1.
    let said = "Go package \"example.com/x\" has inconsistent names aa (a.proto) and bb (b.proto)";
    for rules in [Rules::COMMAND, Rules::PLUGIN] {
        assert_eq!(verdict(&[X1, X2], &[], rules), Err(said.to_string()));
    }
}
