//! Helpers the tests share: scratch directories, seeded trees, tool gates.

use crate::fsx::look_path;
use crate::gopath::{rel, walk};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

/// A scratch directory removed when dropped.
pub struct TempDir(PathBuf);

impl TempDir {
    /// Creates an empty directory.
    pub fn new() -> TempDir {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("buffers-langs-test-{}-{n}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }

    /// Returns the path as text.
    pub fn path(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Writes a file, creating its directories.
pub fn write(path: &str, body: &str) {
    if let Some(parent) = Path::new(path).parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, body).unwrap();
}

/// Writes a stand-in program. `install` makes the file, so this process never has it
/// open for writing: a test that starts a program at that moment would hand the open
/// file on to it, and Linux then refuses to run the stand-in ("text file busy").
pub fn script(path: &Path, body: &str) {
    let text = path.with_extension("txt");
    fs::write(&text, body).unwrap();
    let mut install = Command::new("install");
    let made = install.args(["-m", "755"]).arg(&text).arg(path).status();
    assert!(made.unwrap().success());
    fs::remove_file(&text).unwrap();
}

/// Creates a directory holding the given files.
pub fn seed(files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new();
    for (rel_path, body) in files {
        write(&format!("{}/{rel_path}", dir.path()), body);
    }
    dir
}

/// Lists every file under a directory, relative and sorted, leaving out go.mod.
pub fn tree(dir: &str) -> Vec<String> {
    let mut out: Vec<String> = walk(dir)
        .unwrap()
        .into_iter()
        .filter(|e| !e.is_dir)
        .filter_map(|e| rel(dir, &e.path))
        .filter(|r| r != "go.mod")
        .collect();
    out.sort();
    out
}

/// Turns a slice of literals into owned strings.
pub fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

/// Finds a tool the test needs. A missing one fails the test when
/// BUFFERS_REQUIRE_TOOLCHAINS=1 and otherwise prints one line and returns None.
pub fn require_tool(name: &str) -> Option<PathBuf> {
    if let Some(path) = look_path(name) {
        return Some(path);
    }
    if std::env::var("BUFFERS_REQUIRE_TOOLCHAINS").is_ok_and(|v| v == "1") {
        panic!("{name} is not on PATH and BUFFERS_REQUIRE_TOOLCHAINS=1");
    }
    println!("skipped: {name} is not on PATH");
    None
}
