//! The PascalCase-to-snake_case rename applied to flatc's Go output, and the
//! build-constraint guard that makes it safe. A naive rename silently removes
//! types from the build, and the error surfaces in the consumer's project as
//! "undefined: SensorTest", nowhere near the generator that caused it.

use super::support::{require_tool, seed, strings, tree};
use crate::{go_files_need_renaming, rename_go_files};
use std::process::Command;

#[test]
fn rename_lowercases_and_snakes() {
    let dir = seed(&[
        ("Sensor.go", "package p\n\ntype Sensor struct{}\n"),
        (
            "CreateSensorRequest.go",
            "package p\n\ntype CreateSensorRequest struct{}\n",
        ),
        ("ImageFrame.go", "package p\n\ntype ImageFrame struct{}\n"),
        (
            "sensors/v1/PointCloud.go",
            "package v1\n\ntype PointCloud struct{}\n",
        ),
    ]);
    let n = rename_go_files(&dir.path()).unwrap();
    assert_eq!(n, 4, "renamed {n} files, want 4");
    let want = strings(&[
        "create_sensor_request.go",
        "image_frame.go",
        "sensor.go",
        "sensors/v1/point_cloud.go",
    ]);
    assert_eq!(tree(&dir.path()), want);
}

#[test]
fn build_constrained_names_are_guarded() {
    // Each of these snakes to a name the Go toolchain reads as a build
    // constraint, which drops the type from the package with no error.
    let dir = seed(&[
        ("SensorTest.go", "package p\n\ntype SensorTest struct{}\n"),
        ("SensorLinux.go", "package p\n\ntype SensorLinux struct{}\n"),
        (
            "SensorWindows.go",
            "package p\n\ntype SensorWindows struct{}\n",
        ),
        ("SensorAmd64.go", "package p\n\ntype SensorAmd64 struct{}\n"),
    ]);
    rename_go_files(&dir.path()).unwrap();
    for name in tree(&dir.path()) {
        let base = &name[..name.len() - ".go".len()];
        for bad in ["_test", "_linux", "_windows", "_amd64"] {
            assert!(
                !base.ends_with(bad),
                "{name} ends in {bad:?}, which Go reads as a build constraint"
            );
        }
    }
}

#[test]
fn guarded_names_still_compile_as_one_package() {
    // The guard is only worth anything if the result is still one buildable
    // package. This runs the real go toolchain.
    let Some(go) = require_tool("go") else { return };
    let dir = seed(&[
        ("go.mod", "module probe\n\ngo 1.26\n"),
        (
            "SensorTest.go",
            "package probe\n\ntype SensorTest struct{ X int }\n",
        ),
        (
            "SensorLinux.go",
            "package probe\n\ntype SensorLinux struct{ X int }\n",
        ),
        (
            "use.go",
            "package probe\n\nvar _ = SensorTest{}\nvar _ = SensorLinux{}\n",
        ),
    ]);
    rename_go_files(&dir.path()).unwrap();
    let out = Command::new(go)
        .args(["build", "./..."])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "the renamed package does not build:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn only_go_output_is_renamed() {
    // Java is the counter-case: Sensor.java must contain class Sensor.
    assert!(
        !go_files_need_renaming("flatbuffers", "java"),
        "a Java file name is part of the language"
    );
    assert!(
        !go_files_need_renaming("capnp", "go"),
        "capnpc-go already names files after the schema"
    );
    assert!(
        go_files_need_renaming("flatbuffers", "go"),
        "flatc Go output is the case this exists for"
    );
}
