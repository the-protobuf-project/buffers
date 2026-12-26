//! Where generated code lands and what package it declares. This part of the
//! pipeline has no golden file, so these assert the rules directly.

use super::support::strings;
use crate::packages::jvm_prefix;
use crate::{
    Group, flatc_supports_go_module, group_files, jvm_package_reconcilable,
    kotlin_honours_jvm_package, plan,
};
use std::collections::BTreeMap;

/// Builds a group over one directory and its files.
fn group(dir: &str, files: &[&str], namespace: &str) -> Group {
    Group {
        dir: dir.into(),
        files: strings(files),
        namespace: namespace.into(),
        ..Group::default()
    }
}

fn has_flag(flags: &[String], want: &str) -> bool {
    flags.iter().any(|f| f == want)
}

#[test]
fn plan_mirrors_source_tree_for_flat_languages() {
    let groups = [
        group("sensors/v1", &["sensors/v1/sensors.fbs"], "sensors.v1"),
        group("buffers", &["buffers/wellknown.fbs"], "buffers.wellknown"),
    ];
    // C++ emits one flat file per schema, so without a per-directory invocation
    // every schema lands in one directory and same-named files collide.
    let got = plan("flatbuffers", "cpp", "schema", "out", &groups);
    assert_eq!(got.len(), 2, "want one invocation per source directory");
    assert_eq!(
        got[0].out_dir, "out/sensors/v1",
        "output must mirror the proto tree"
    );
    assert_eq!(got[1].out_dir, "out/buffers");
}

#[test]
fn plan_does_not_double_nest_self_nesting_languages() {
    let groups = [group(
        "sensors/v1",
        &["sensors/v1/sensors.fbs"],
        "sensors.v1",
    )];
    for lang in ["go", "java", "kotlin", "python"] {
        let got = plan("flatbuffers", lang, "schema", "out", &groups);
        assert_eq!(
            got[0].out_dir, "out",
            "{lang}: the generator nests by namespace itself"
        );
    }
}

#[test]
fn capnp_rust_and_cpp_are_not_nested_twice() {
    let groups = [group(
        "bacnet/object/v1",
        &["bacnet/object/v1/value.capnp"],
        "",
    )];
    for lang in ["rust", "c++", "cpp"] {
        let got = plan("capnp", lang, "schema", "out", &groups);
        assert!(
            got.len() == 1 && got[0].out_dir == "out",
            "capnp {lang}: OutDir = {:?}, want out",
            got[0].out_dir
        );
    }
    // flatc's C++ and Swift really are flat, and still mirror the tree.
    let got = plan("flatbuffers", "swift", "schema", "out", &groups);
    assert_eq!(got[0].out_dir, "out/bacnet/object/v1");
}

#[test]
fn flat_languages_keep_include_prefixes() {
    let groups = [group("sensors/v1", &["sensors/v1/sensors.fbs"], "")];
    let got = plan("flatbuffers", "cpp", "schema", "out", &groups);
    assert!(
        has_flag(&got[0].flags, "--keep-prefix"),
        "cpp flags {:?} lack --keep-prefix",
        got[0].flags
    );
    let got = plan("flatbuffers", "go", "schema", "out", &groups);
    assert!(
        !has_flag(&got[0].flags, "--keep-prefix"),
        "go flags {:?} carry --keep-prefix",
        got[0].flags
    );
}

#[test]
fn package_flags_follow_the_proto_options() {
    let mut g = group("sensors/v1", &["sensors/v1/sensors.fbs"], "sensors.v1");
    g.jvm_package = "com.sensors.v1".into();
    g.go_package = "sensorsv1".into();

    let java = plan("flatbuffers", "java", "schema", "out", &[g.clone()])
        .remove(0)
        .flags;
    assert_eq!(java, strings(&["--java-package-prefix", "com"]));

    // The module flag is conditional on the installed flatc knowing it, so the
    // assertion follows the same capability check the code does.
    g.go_module = "example.com/gen".into();
    let golang = plan("flatbuffers", "go", "schema", "out", &[g.clone()])
        .remove(0)
        .flags;
    let mut want = strings(&["--go-namespace", "sensorsv1"]);
    if flatc_supports_go_module() {
        want.extend(strings(&["--go-module-name", "example.com/gen"]));
    }
    assert_eq!(golang, want);

    // Kotlin: flatc ignores the Java option, so passing it would imply the
    // package was honoured when it is not.
    let kotlin = plan("flatbuffers", "kotlin", "schema", "out", &[g])
        .remove(0)
        .flags;
    assert!(
        !has_flag(&kotlin, "--java-package-prefix"),
        "kotlin flags {kotlin:?} pass a Java-only option"
    );
}

#[test]
fn jvm_prefix_only_when_reconcilable() {
    let cases = [
        ("com.sensors.v1", "sensors.v1", Some("com")),
        ("com.example.sensors.v1", "sensors.v1", Some("com.example")),
        // Not ending with the namespace: nothing can be prepended, no flag guessed.
        ("com.example.api", "sensors.v1", None),
        // Nothing to do.
        ("sensors.v1", "sensors.v1", None),
        ("", "sensors.v1", None),
    ];
    for (jvm, namespace, want) in cases {
        assert_eq!(
            jvm_prefix(jvm, namespace).as_deref(),
            want,
            "jvm_prefix({jvm:?}, {namespace:?})"
        );
    }
    assert!(
        !jvm_package_reconcilable("com.example.api", "sensors.v1"),
        "no warning would be issued"
    );
    assert!(
        jvm_package_reconcilable("com.sensors.v1", "sensors.v1"),
        "a spurious warning would be issued"
    );
}

#[test]
fn kotlin_never_honours_a_distinct_jvm_package() {
    assert!(
        !kotlin_honours_jvm_package("com.sensors.v1", "sensors.v1"),
        "flatc has no Kotlin package option"
    );
    assert!(
        kotlin_honours_jvm_package("sensors.v1", "sensors.v1"),
        "equal needs no warning"
    );
}

#[test]
fn group_files_buckets_by_directory() {
    let got = group_files(&strings(&[
        "sensors/v1/sensors.fbs",
        "buffers/wellknown.fbs",
        "sensors/v1/enums.fbs",
        "root.fbs",
    ]));
    let mut want: BTreeMap<String, Vec<String>> = BTreeMap::new();
    want.insert(
        "sensors/v1".into(),
        strings(&["sensors/v1/enums.fbs", "sensors/v1/sensors.fbs"]),
    );
    want.insert("buffers".into(), strings(&["buffers/wellknown.fbs"]));
    want.insert(String::new(), strings(&["root.fbs"]));
    assert_eq!(got, want);
}
