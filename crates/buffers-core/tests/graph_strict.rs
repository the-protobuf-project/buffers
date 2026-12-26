//! The package lint of the ROS names and the way a strictness turns the
//! problems of the build into one error, with the texts of the Go code.

mod model;

use buffers_core::graph::Options;
use model::inline::{build_of, schema_of};

/// A struct that holds a string.
const BAD_STRUCT: &str = r#"syntax = "proto3";
package t.v2;
import "buffers/v1/annotations.proto";
message Bad {
  option (buffers.v1.message) = {layout: LAYOUT_STRUCT};
  string label = 1;
}
"#;

/// A file of package t.v1 that gives its ROS package, or not.
fn ros_file(msg: &str, ros: Option<&str>) -> String {
    let option = ros.map_or(String::new(), |r| {
        format!("option (buffers.v1.file) = {{ros_package: \"{r}\"}};")
    });
    format!(
        "syntax = \"proto3\";\npackage t.v1;\nimport \"buffers/v1/annotations.proto\";\n{option}\nmessage {msg} {{ int32 x = 1; }}\n"
    )
}

/// The two files of a package that disagree about their ROS package.
fn split() -> [(&'static str, String); 2] {
    [
        ("t/v1/a.proto", ros_file("A", Some("a_pkg"))),
        ("t/v1/b.proto", ros_file("B", None)),
    ]
}

fn as_refs<'a>(files: &'a [(&'static str, String)]) -> Vec<(&'static str, &'a str)> {
    files.iter().map(|(n, s)| (*n, s.as_str())).collect()
}

#[test]
fn a_package_split_across_ros_packages_is_reported_once() {
    let files = split();
    let s = schema_of(&as_refs(&files));
    assert_eq!(s.diags.len(), 1);
    let d = &s.diags[0];
    assert_eq!((d.rule.name(), d.node.as_str()), ("lint", "t.v1"));
    assert_eq!(
        d.message,
        "proto package t.v1 is split across 2 ROS packages: a_pkg (t/v1/a.proto); t_v1 (t/v1/b.proto)"
    );
    assert_eq!(
        d.hint,
        "set the same (buffers.v1.file).ros_package on every file of the package — the default is derived per file, so omitting it on one file splits that file's types out"
    );
}

#[test]
fn a_strictness_turns_the_problems_it_names_into_one_error() {
    let files = split();
    let opts = Options {
        strict: "true".into(),
        lock_path: String::new(),
    };
    let err = build_of(&as_refs(&files), &[], &opts)
        .err()
        .unwrap_or_default();
    assert!(err.starts_with("1 schema problem(s):\n  - lint: t.v1: proto package t.v1 is split across 2 ROS packages"), "{err}");
    assert!(
        err.contains("\n    fix: set the same (buffers.v1.file).ros_package"),
        "{err}"
    );
}

#[test]
fn only_the_rules_named_as_errors_fail_the_build() {
    let mut files = split().to_vec();
    files.push(("t/v1/bad.proto", BAD_STRUCT.to_string()));
    let mk = |strict: &str| Options {
        strict: strict.into(),
        lock_path: String::new(),
    };
    let err = build_of(&as_refs(&files), &[], &mk("layout:error"))
        .err()
        .unwrap_or_default();
    assert!(
        err.starts_with("1 schema problem(s):\n  - layout: t.v2.Bad:"),
        "{err}"
    );
    let ok = build_of(&as_refs(&files), &[], &mk("layout:warn,lint:warn"));
    assert_eq!(ok.map(|s| s.diags.len()), Ok(2));
}

#[test]
fn a_strictness_that_does_not_parse_stops_the_build_with_its_text() {
    let opts = Options {
        strict: "bogus:error".into(),
        lock_path: String::new(),
    };
    let err = build_of(&as_refs(&split()), &[], &opts)
        .err()
        .unwrap_or_default();
    assert_eq!(
        err,
        "strict: unknown rule \"bogus\" (valid rules: layout, lint, ordinal, target)"
    );
}
