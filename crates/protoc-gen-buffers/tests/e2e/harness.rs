//! Runs the built plugin under kiln and reads back what it wrote.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Every file one run wrote, by path relative to the output directory.
pub type Tree = BTreeMap<String, Vec<u8>>;

/// Every target the plugin renders.
pub const TARGETS: [&str; 5] = ["capnp", "flatbuffers", "ros", "thrift", "wire"];

/// The root of the repository.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The descriptor set of the example protos, which are checked in because they
/// import googleapis.
pub fn descriptor_set() -> PathBuf {
    let path = repo_root().join("examples/descriptors.binpb");
    assert!(path.is_file(), "descriptor set missing: {}", path.display());
    path
}

/// Runs kiln on `input` with the plugin, writing to `out`. `params` are the
/// plugin's options. The plugin binary is put first on PATH, which is where kiln
/// looks for protoc-gen-buffers. The working directory is the parent of `out`.
pub fn run_kiln(input: &Path, out: &Path, params: &[(&str, &str)]) -> Result<(), String> {
    // Absolute, as kiln runs in another directory (Bazel gives relative paths).
    let plugin =
        std::path::absolute(env!("CARGO_BIN_EXE_protoc-gen-buffers")).map_err(|e| e.to_string())?;
    let input = std::path::absolute(input).map_err(|e| e.to_string())?;
    let mut dirs: Vec<PathBuf> = plugin.parent().map(Path::to_path_buf).into_iter().collect();
    dirs.extend(
        std::env::var_os("PATH")
            .iter()
            .flat_map(std::env::split_paths),
    );
    let path = std::env::join_paths(dirs).map_err(|e| e.to_string())?;
    let kiln = std::env::var_os("KILN").unwrap_or_else(|| "kiln".into());
    let kiln = if Path::new(&kiln).components().count() > 1 {
        std::path::absolute(&kiln)
            .map_err(|e| e.to_string())?
            .into_os_string()
    } else {
        kiln
    };
    let mut cmd = Command::new(kiln);
    cmd.env("PATH", path)
        .current_dir(out.parent().unwrap_or(Path::new(".")))
        .arg(format!("--emit=buffers={}", out.display()));
    for (key, value) in params {
        cmd.arg("-C").arg(format!("buffers.{key}={value}"));
    }
    let output = cmd
        .arg(input)
        .output()
        .map_err(|e| format!("run kiln: {e}"))?;
    if output.status.success() {
        return Ok(());
    }
    Err(format!(
        "kiln exited with {:?}\n{}{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    ))
}

/// Reads a directory into a tree. A directory that is not there is an empty tree.
pub fn read_tree(dir: &Path) -> Tree {
    let mut out = Tree::new();
    collect(dir, dir, &mut out);
    out
}

/// Adds every file under `dir` to `out`, named relative to `root`.
fn collect(root: &Path, dir: &Path, out: &mut Tree) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(root, &path, out);
        } else if let (Ok(rel), Ok(body)) = (path.strip_prefix(root), fs::read(&path)) {
            out.insert(rel.to_string_lossy().replace('\\', "/"), body);
        }
    }
}

/// Renders the example protos through one target with an empty ledger, the way
/// the Go harness does, and returns the files. Any failure fails the test.
pub fn render(target: &str) -> Tree {
    render_with(target, &[])
}

/// Like `render`, with more plugin options.
pub fn render_with(target: &str, extra: &[(&str, &str)]) -> Tree {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let out = dir.path().join("out");
    let mut params = vec![("target", target), ("lock", "")];
    params.extend_from_slice(extra);
    if let Err(e) = run_kiln(&descriptor_set(), &out, &params) {
        panic!("render {target}: {e}");
    }
    read_tree(&out)
}
