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
use std::path::{Path, PathBuf};
use std::process::Command;

/// The include directory of the flatbuffers C++ runtime: FLATBUFFERS_INCLUDE, else
/// the one of Homebrew. None when it holds no headers.
fn flatbuffers_include() -> Option<PathBuf> {
    let dir = match std::env::var_os("FLATBUFFERS_INCLUDE") {
        Some(dir) => PathBuf::from(dir),
        None => {
            let out = Command::new("brew")
                .args(["--prefix", "flatbuffers"])
                .output()
                .ok()?;
            Path::new(String::from_utf8_lossy(&out.stdout).trim()).join("include")
        }
    };
    dir.join("flatbuffers/flatbuffers.h")
        .is_file()
        .then_some(dir)
}

#[test]
fn generated_cpp_compiles_from_a_mirrored_tree() {
    let (Some(flatc), Some(cxx)) = (require_tool("flatc"), require_tool("c++")) else {
        return;
    };
    let Some(include) = flatbuffers_include() else {
        return skip_toolchain("no flatbuffers headers: set FLATBUFFERS_INCLUDE or use brew");
    };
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
