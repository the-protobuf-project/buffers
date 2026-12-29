//! What the nanopb tests share: the lines doctor and targets add, a project in a temporary directory, and the binary
//! run in it with the project's `bin` as the whole PATH.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

/// The line `buffers targets` adds about nanopb when its generator is missing.
pub const NANOPB_LINE: &str = "nanopb is a target too: it emits .options, for c on microcontrollers: nanopb_generator (NOT on PATH — run: buffers doctor)";

/// What `buffers doctor` appends to the recording when the generator is missing and
/// no package manager is recognized.
pub const NANOPB_BLOCK: &str = "
NANOPB LANGUAGE  COMPILER          STATUS
c                nanopb_generator  NOT INSTALLED (optional)

nanopb/c (nanopb_generator):
  install: see https://jpa.kapsi.fi/nanopb/
           Without Homebrew, in a Python virtual environment: pip install nanopb.
           no package manager recognized here; the recipes this build knows:
             brew  brew install nanopb

nanopb is optional: only the nanopb target needs it, and buffers.yaml asks it for no C.
";

/// The line `buffers targets` adds about eRPC when erpcgen is missing.
pub const ERPC_LINE: &str = "erpc is a target too: it emits .erpc, for c, python, java that calls from one chip to another: erpcgen (NOT on PATH — run: buffers doctor)";

/// What `buffers doctor` appends after that when erpcgen is missing.
pub const ERPC_BLOCK: &str = "
ERPC LANGUAGE    COMPILER  STATUS
c, python, java  erpcgen   NOT INSTALLED (optional)

erpc (erpcgen):
  install: see https://github.com/EmbeddedRPC/erpc/releases
           Take erpcgen from the zip for this system and put it on PATH.
           The erpc of Homebrew is another program. PyPI's erpc is the Python runtime, without erpcgen.

erpcgen is optional: only the erpc target needs it, and buffers.yaml asks it for no language.
";

/// Writes a file, making its directories.
pub fn write(path: &Path, body: &str) {
    std::fs::create_dir_all(path.parent().unwrap_or(path)).unwrap_or_default();
    std::fs::write(path, body).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

/// Writes an executable file below `dir`. `install` makes it, so this process never has
/// it open for writing: a test that starts a program at that moment would hand the open
/// file on to it, and Linux then refuses to run the script ("text file busy").
pub fn script(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    let text = path.with_extension("txt");
    write(&text, body);
    let mut install = std::process::Command::new("install");
    let made = install.args(["-m", "755"]).arg(&text).arg(&path).status();
    assert!(made.is_ok_and(|s| s.success()), "install {name}");
    std::fs::remove_file(&text).unwrap_or_default();
}

/// A project with `proto/p/v1/p.proto`, these entries and an empty `bin`.
pub fn project(proto: &str, entries: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    write(&dir.path().join("proto/p/v1/p.proto"), proto);
    let head = "version: v1\nproto:\n  paths: [proto]\n  imports: [imports]\nout: out\nlock: buffers.lock\ngenerate:\n";
    write(
        &dir.path().join("buffers.yaml"),
        &format!("{head}{entries}"),
    );
    std::fs::create_dir_all(dir.path().join("imports")).unwrap_or_default();
    std::fs::create_dir_all(dir.path().join("bin")).unwrap_or_default();
    dir
}

/// Runs the binary in `dir` with only its `bin` on PATH.
pub fn run(dir: &Path, args: &[&str]) -> (String, String, i32) {
    run_on(dir, dir.join("bin").as_os_str(), args)
}

/// Runs the binary in `dir` with this PATH: stdout, stderr and the exit code.
pub fn run_on(dir: &Path, path: &std::ffi::OsStr, args: &[&str]) -> (String, String, i32) {
    let binary = std::path::absolute(env!("CARGO_BIN_EXE_buffers")).unwrap_or_default();
    let mut cmd = Command::new(binary);
    // Under Bazel KILN is relative to the runfiles; the binary runs in `dir`.
    if let Some(k) = std::env::var_os("KILN") {
        cmd.env("KILN", std::path::absolute(k).unwrap_or_default());
    }
    let out = cmd
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("NO_COLOR", "1")
        .output()
        .unwrap_or_else(|e| panic!("run buffers: {e}"));
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

/// The ledger and every file below `out`, by path relative to the project.
pub fn read_tree(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut todo = vec![dir.join("out"), dir.join("buffers.lock")];
    while let Some(path) = todo.pop() {
        if let Ok(entries) = std::fs::read_dir(&path) {
            todo.extend(entries.flatten().map(|e| e.path()));
        } else if let (Ok(rel), Ok(body)) = (path.strip_prefix(dir), std::fs::read(&path)) {
            out.insert(rel.to_string_lossy().into_owned(), body);
        }
    }
    out
}
