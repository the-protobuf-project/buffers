//! The language code flatc writes, compiled rather than trusted.
//!
//! Both cases shipped as real bugs that no other check saw. flatc exits 0 on Go
//! whose cross-package imports resolve against no module, and a C++ tree laid out
//! to mirror the protos does not build unless the include statements carry their
//! paths.

use crate::drive::{MODULE, build_go, groups, requests, run_flatc};
use crate::harness::render;
use crate::tools::{first_lines, require_tool, run_in, skip_toolchain, write_tree};
use buffers_langs::flatc_supports_go_module;
use std::fs;
use std::process::Command;

#[test]
fn generated_cpp_compiles_from_a_mirrored_tree() {
    let (Some(flatc), Some(cxx), Some(brew)) = (
        require_tool("flatc"),
        require_tool("c++"),
        require_tool("brew"),
    ) else {
        return;
    };
    let prefix = Command::new(brew)
        .args(["--prefix", "flatbuffers"])
        .output();
    let Some(prefix) = prefix.ok().filter(|o| o.status.success()) else {
        return skip_toolchain("flatbuffers headers not locatable via brew");
    };
    let include = format!("{}/include", String::from_utf8_lossy(&prefix.stdout).trim());
    let schema = write_tree(&render("flatbuffers"));
    let out = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let reqs = requests(
        "flatbuffers",
        "cpp",
        schema.path(),
        out.path(),
        &groups(schema.path(), ".fbs", ""),
    );
    run_flatc(&flatc, "--cpp", schema.path(), &reqs);
    // The deepest header pulls in every other through the generated includes.
    let probe = out.path().join("probe.cc");
    let source = "#include \"sensors/v1/sensors_generated.h\"\nint main() { return 0; }\n";
    fs::write(&probe, source).unwrap_or_else(|e| panic!("write probe: {e}"));
    let mut cmd = Command::new(cxx);
    cmd.args(["-std=c++17", "-I"])
        .arg(out.path())
        .arg("-I")
        .arg(include);
    cmd.arg("-fsyntax-only").arg(&probe);
    if let Err(e) = run_in(out.path(), cmd) {
        panic!(
            "generated C++ does not compile from its mirrored tree: {}",
            first_lines(&e, 12)
        );
    }
}

#[test]
fn generated_go_compiles() {
    let (Some(flatc), Some(go)) = (require_tool("flatc"), require_tool("go")) else {
        return;
    };
    // Without --go-module-name the generated Go imports cross-package types by
    // bare namespace path, so the honest signal on an old flatc is a skip.
    if !flatc_supports_go_module() {
        return skip_toolchain("flatc predates --go-module-name (added in flatbuffers 23.1.4)");
    }
    let schema = write_tree(&render("flatbuffers"));
    let out = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let reqs = requests(
        "flatbuffers",
        "go",
        schema.path(),
        out.path(),
        &groups(schema.path(), ".fbs", MODULE),
    );
    run_flatc(&flatc, "--go", schema.path(), &reqs);
    build_go(&go, out.path(), false);
}
