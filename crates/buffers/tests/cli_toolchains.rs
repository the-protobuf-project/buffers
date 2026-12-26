//! `buffers targets` and `buffers doctor` (runs targets, doctor, doctor-strict
//! and the machine-dependent md-* runs of the recorded baseline).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Runs the binary with `path_dir` as the whole PATH.
fn run(path_dir: &Path, args: &[&str]) -> (String, String, i32) {
    let out: Output = Command::new(env!("CARGO_BIN_EXE_buffers"))
        .args(args)
        .env("PATH", path_dir)
        .output()
        .unwrap_or_else(|e| panic!("run buffers: {e}"));
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

/// A directory to use as an empty PATH.
fn empty_path() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"))
}

/// Puts an executable shell script that prints `says` into `dir`.
fn tool(dir: &Path, name: &str, says: &str) {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join(name);
    if let Err(e) = std::fs::write(&path, format!("#!/bin/sh\necho \"{says}\"\n")) {
        panic!("write {name}: {e}");
    }
    if let Err(e) = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)) {
        panic!("chmod {name}: {e}");
    }
}

/// A recorded stdout of the Go tool.
fn recorded(run_id: &str) -> String {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "../../testdata/_baseline/expected/cli",
        run_id,
        "stdout",
    ]
    .iter()
    .collect();
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// Everything after the machine-dependent platform line.
fn after_platform(text: &str) -> &str {
    text.split_once('\n').map_or("", |(_, rest)| rest)
}

/// The line `buffers targets` adds about C when flatcc is missing.
const C_LINE: &str = "flatbuffers C is compiled by flatcc, because flatc has no C generator: flatcc (NOT on PATH — run: buffers doctor)";

/// What `buffers doctor` appends to the recording when flatcc is missing and no
/// package manager is recognized.
const C_BLOCK: &str = "
FLATBUFFERS LANGUAGE  COMPILER  STATUS
c                     flatcc    NOT INSTALLED (optional)

flatbuffers/c (flatcc):
  install: see https://github.com/dvidelabs/flatcc
           Without Homebrew, build it from source with CMake.
           no package manager recognized here; the recipes this build knows:
             brew  brew install flatcc

flatcc is optional: only flatbuffers C needs it, and buffers.yaml asks for none.
";

/// Takes the platform line off, and returns what the recording said after it.
fn recorded_after_platform(run_id: &str) -> String {
    after_platform(&recorded(run_id)).to_string()
}

#[test]
fn targets_with_no_toolchain_is_the_go_tool_plus_c_and_its_line() {
    let dir = empty_path();
    let (out, err, code) = run(dir.path(), &["targets"]);
    assert_eq!((err.as_str(), code), ("", 0));
    let want =
        recorded("targets").replacen("\nros and wire", &format!("\n{C_LINE}\n\nros and wire"), 1);
    assert_eq!(out, want);
}

#[test]
fn doctor_with_no_toolchain_is_the_go_tool_plus_the_flatcc_block() {
    let dir = empty_path();
    let (out, err, code) = run(dir.path(), &["doctor"]);
    assert_eq!((err.as_str(), code), ("", 0));
    assert!(out.starts_with("platform: "));
    let want = recorded_after_platform("doctor") + C_BLOCK;
    assert_eq!(after_platform(&out), want);
}

#[test]
fn doctor_strict_fails_when_something_is_missing() {
    let dir = empty_path();
    let (out, err, code) = run(dir.path(), &["doctor", "--strict"]);
    let want = recorded_after_platform("doctor-strict") + C_BLOCK;
    assert_eq!(after_platform(&out), want);
    // The recording says 3, and so does this: no config asks for C, so flatcc is not counted.
    assert_eq!((err.as_str(), code), ("Error: 3 compiler(s) missing\n", 1));
    let (_, err, code) = run(dir.path(), &["doctor", "--strict=false"]);
    assert_eq!((err.as_str(), code), ("", 0));
}

#[test]
fn installed_compilers_show_their_versions_and_the_capnp_generators() {
    let dir = empty_path();
    tool(dir.path(), "flatc", "flatc version 1.2.3");
    tool(dir.path(), "capnp", "Cap'n Proto version 4.5");
    tool(dir.path(), "thrift", "Thrift version 0.6");
    tool(dir.path(), "capnpc-go", "");
    let (out, _, code) = run(dir.path(), &["doctor"]);
    assert_eq!(code, 0);
    assert!(out.contains("flatbuffers  flatc     ok — flatc version 1.2.3\n"));
    assert!(out.contains("capnp        capnp     ok — Cap'n Proto version 4.5\n"));
    assert!(out.contains("thrift       thrift    ok — Thrift version 0.6\n"));
    assert!(out.contains("CAPNP GENERATOR  BINARY            STATUS         INSTALL\n"));
    assert!(out.contains("c++              built into capnp  ok             \n"));
    assert!(out.contains("go               capnpc-go         ok             \n"));
    assert!(
        out.contains("rust             capnpc-rust       NOT INSTALLED  cargo install capnpc\n")
    );
    assert!(out.contains("python needs no generator at all: pycapnp loads the .capnp at run time"));
    let (_, err, code) = run(dir.path(), &["doctor", "--strict"]);
    assert_eq!((err.as_str(), code), ("Error: 5 compiler(s) missing\n", 1));
    let (out, _, _) = run(dir.path(), &["targets"]);
    assert!(out.contains("flatc (installed)"));
    assert!(out.contains("c++ (built into capnp)  installed"));
    assert!(out.contains("go (capnpc-go)          installed"));
}

#[test]
fn an_installed_flatcc_shows_its_version_line_and_is_not_counted_missing() {
    use std::os::unix::fs::PermissionsExt;
    let dir = empty_path();
    let path = dir.path().join("flatcc");
    let banner = "#!/bin/sh\nprintf 'flatcc FlatBuffers schema compiler for C by dvide.com\\nversion: 0.6.4\\n'\n";
    std::fs::write(&path, banner).unwrap_or_else(|e| panic!("write flatcc: {e}"));
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap_or_default();
    let (out, _, _) = run(dir.path(), &["doctor"]);
    assert!(
        out.contains("c                     flatcc    ok — version: 0.6.4\n"),
        "{out}"
    );
    assert!(!out.contains("flatbuffers/c (flatcc)"));
    let (_, err, _) = run(dir.path(), &["doctor", "--strict"]);
    assert_eq!(err, "Error: 3 compiler(s) missing\n");
    let (out, _, _) = run(dir.path(), &["targets"]);
    assert!(
        out.contains("flatc has no C generator: flatcc (installed)"),
        "{out}"
    );
}

#[test]
fn doctor_says_so_when_everything_is_there() {
    let dir = empty_path();
    for name in ["flatc", "capnp", "thrift", "flatcc"] {
        tool(dir.path(), name, "v 1");
    }
    for lang in ["csharp", "go", "java", "rust", "ts"] {
        tool(dir.path(), &format!("capnpc-{lang}"), "");
    }
    let (out, err, code) = run(dir.path(), &["doctor", "--strict"]);
    assert_eq!((err.as_str(), code), ("", 0));
    assert!(out.ends_with("\nEverything buffers can drive is installed.\n"));
}

#[test]
fn the_platform_line_names_the_os_and_architecture_as_go_does() {
    let dir = empty_path();
    let (out, _, _) = run(dir.path(), &["doctor"]);
    let first = out.lines().next().unwrap_or_default();
    let want = format!(
        "platform: {}/{}",
        if cfg!(target_os = "macos") {
            "darwin"
        } else {
            std::env::consts::OS
        },
        match std::env::consts::ARCH {
            "x86_64" => "amd64",
            "aarch64" => "arm64",
            other => other,
        }
    );
    assert_eq!(first, want);
}
