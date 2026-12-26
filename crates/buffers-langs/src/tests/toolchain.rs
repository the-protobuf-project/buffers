//! Runs the real compilers over a small schema, to check the command lines and
//! the layout fixes end to end. A missing tool fails the test when
//! BUFFERS_REQUIRE_TOOLCHAINS=1 and is named in one line otherwise.

use super::support::{TempDir, require_tool, seed, strings, tree, write};
use crate::{Request, run, run_with_go_rename, schema_files, thrift_generators, version};

/// Builds a request over a seeded schema directory.
fn request(target: &str, lang: &str, schema: &TempDir, out: &TempDir, files: &[&str]) -> Request {
    Request {
        target: target.into(),
        language: lang.into(),
        schema_dir: schema.path(),
        out_dir: format!("{}/gen", out.path()),
        files: strings(files),
        ..Request::default()
    }
}

#[test]
fn flatc_generates_cpp_into_the_out_dir() {
    if require_tool("flatc").is_none() {
        return;
    }
    let schema = seed(&[(
        "sensor.fbs",
        "namespace demo;\ntable Sensor { id: int; }\nroot_type Sensor;\n",
    )]);
    let out = TempDir::new();
    run(&request(
        "flatbuffers",
        "cpp",
        &schema,
        &out,
        &["sensor.fbs"],
    ))
    .unwrap();
    assert_eq!(tree(&out.path()), strings(&["gen/sensor_generated.h"]));
    assert!(
        version("flatbuffers").starts_with("flatc"),
        "version = {:?}",
        version("flatbuffers")
    );
}

#[test]
fn flatc_go_output_is_renamed_through_staging_and_a_rerun_replaces() {
    if require_tool("flatc").is_none() {
        return;
    }
    let schema = seed(&[(
        "sensor.fbs",
        "namespace demo;\ntable ImageFrame { id: int; }\n",
    )]);
    let out = TempDir::new();
    let req = request("flatbuffers", "go", &schema, &out, &["sensor.fbs"]);
    for _ in 0..2 {
        let n = run_with_go_rename(&req).unwrap();
        assert_eq!(n, 1, "renamed {n} files, want 1");
        assert_eq!(tree(&out.path()), strings(&["gen/demo/image_frame.go"]));
    }
}

#[test]
fn flatc_reports_a_language_it_has_no_flag_for() {
    if require_tool("flatc").is_none() {
        return;
    }
    let schema = seed(&[("sensor.fbs", "table Sensor { id: int; }\n")]);
    let out = TempDir::new();
    let err = run(&request(
        "flatbuffers",
        "cobol",
        &schema,
        &out,
        &["sensor.fbs"],
    ))
    .unwrap_err();
    assert!(
        err.to_string().starts_with(
            "flatc has no generator for \"cobol\"; it supports: c++, cpp, csharp, dart"
        )
    );
}

#[test]
fn capnp_generates_cpp_and_rust_and_lists_the_schema() {
    if require_tool("capnp").is_none() {
        return;
    }
    let body = "@0xdbb9ad1f14bf0b36;\nstruct Sensor { id @0 :Int32; }\n";
    let schema = seed(&[("sensors/v1/sensor.capnp", body)]);
    assert_eq!(
        schema_files(&schema.path(), ".capnp").unwrap(),
        strings(&["sensors/v1/sensor.capnp"])
    );
    let out = TempDir::new();
    let files = ["sensors/v1/sensor.capnp"];
    run(&request("capnp", "cpp", &schema, &out, &files)).unwrap();
    assert!(
        tree(&out.path()).contains(&"gen/sensors/v1/sensor.capnp.h".to_string()),
        "{:?}",
        tree(&out.path())
    );
    if require_tool("capnpc-rust").is_none() {
        return;
    }
    let out = TempDir::new();
    run(&request("capnp", "rust", &schema, &out, &files)).unwrap();
    assert!(
        tree(&out.path()).contains(&"gen/sensors/v1/sensor_capnp.rs".to_string()),
        "{:?}",
        tree(&out.path())
    );
}

#[test]
fn thrift_compiles_one_file_per_run_with_the_package_prefix() {
    if require_tool("thrift").is_none() {
        return;
    }
    assert!(
        thrift_generators().contains("go"),
        "thrift offers {:?}",
        thrift_generators()
    );
    let schema = seed(&[]);
    write(
        &format!("{}/a.thrift", schema.path()),
        "namespace go demo\nstruct A { 1: i32 id }\n",
    );
    write(
        &format!("{}/b.thrift", schema.path()),
        "namespace go other\nstruct B { 1: i32 id }\n",
    );
    let out = TempDir::new();
    let mut req = request("thrift", "go", &schema, &out, &["a.thrift", "b.thrift"]);
    req.options = strings(&["package_prefix=example.com/gen/"]);
    run(&req).unwrap();
    let got = tree(&out.path());
    assert!(
        got.iter().any(|f| f.starts_with("gen/demo/"))
            && got.iter().any(|f| f.starts_with("gen/other/")),
        "{got:?}"
    );
}

#[test]
fn capnp_reports_a_missing_generator_plugin() {
    if require_tool("capnp").is_none() {
        return;
    }
    let schema = seed(&[(
        "a.capnp",
        "@0xdbb9ad1f14bf0b36;\nstruct A { id @0 :Int32; }\n",
    )]);
    let out = TempDir::new();
    let mut req = request("capnp", "csharp", &schema, &out, &["a.capnp"]);
    req.target = "capnp".into();
    if crate::fsx::look_path("capnpc-csharp").is_none() {
        let msg = run(&req).unwrap_err().to_string();
        assert!(msg.starts_with("capnpc-csharp is not on PATH, and capnp needs it to produce csharp.\n    Cap'n Proto"), "{msg}");
        assert!(
            msg.ends_with("install: see https://github.com/c80k/capnproto-dotnet"),
            "{msg}"
        );
    }
}

#[test]
fn a_target_without_a_toolchain_says_so() {
    let req = Request {
        target: "ros".into(),
        language: "cpp".into(),
        ..Request::default()
    };
    let err = run(&req).unwrap_err();
    assert!(err.is_no_toolchain());
    assert!(
        err.to_string()
            .starts_with("no toolchain to invoke for target \"ros\": its code generation")
    );
}
