//! The work directory of a run, laid out as `scripts/baseline/lib.sh` does.

use super::runs::Run;
use crate::model::cases::{baseline, root};
use buffers_core::targets::Target;
use std::process::Command;
use std::fs;
use std::path::{Path, PathBuf};

/// Unwraps an I/O result, or fails the test naming what was being done.
fn io<T>(r: std::io::Result<T>, what: &Path) -> T {
    r.unwrap_or_else(|e| panic!("{}: {e}", what.display()))
}

/// Copies a file, or a directory with all it holds.
fn copy(from: &Path, to: &Path) {
    if from.is_dir() {
        io(fs::create_dir_all(to), to);
        for e in io(fs::read_dir(from), from) {
            let e = io(e, from);
            copy(&e.path(), &to.join(e.file_name()));
        }
    } else {
        if let Some(dir) = to.parent() {
            io(fs::create_dir_all(dir), dir);
        }
        io(fs::copy(from, to), from);
    }
}

/// Makes a fresh work directory for a run and fills it: the link file's
/// mappings, the case's protos, its files, the run's own files, then the
/// deletions of `.rm`. `out` is made, as the protoc host does.
pub fn prepare(target: &str, run: &Run) -> PathBuf {
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR")).join("targetkit");
    let dir = tmp.join(format!("{target}-{}-{}", run.case, run.name));
    let _ = fs::remove_dir_all(&dir);
    let case = baseline().join("cases").join(&run.case);
    io(fs::create_dir_all(dir.join("proto")), &dir);
    io(fs::create_dir_all(dir.join("out")), &dir);
    if let Ok(link) = fs::read_to_string(case.join("link")) {
        for line in link.lines().filter(|l| !l.trim().is_empty()) {
            let (src, dst) = line
                .split_once(' ')
                .unwrap_or_else(|| panic!("{}: bad link line {line:?}", run.case));
            copy(&root().join(src), &dir.join(dst.trim()));
        }
    }
    for (from, to) in [
        (case.join("proto"), dir.join("proto")),
        (case.join("files"), dir.clone()),
        (case.join(format!("files.{}", run.name)), dir.clone()),
    ] {
        if from.is_dir() {
            copy(&from, &to);
        }
    }
    let rm = dir.join(".rm");
    if let Ok(list) = fs::read_to_string(&rm) {
        for p in list.lines().filter(|p| !p.is_empty()) {
            let _ = fs::remove_dir_all(dir.join(p)).or_else(|_| fs::remove_file(dir.join(p)));
        }
        let _ = fs::remove_file(rm);
    }
    dir
}

/// Gives the parameters an absolute ledger path in the work directory: the
/// plugin reads and writes it relative to the working directory, which a test
/// cannot change for one run. A `lock=` with a relative path is joined to the
/// directory; with no `lock=` the default is put first, so a later one wins.
pub fn with_lock_in(params: &str, dir: &Path) -> String {
    let at = |v: &str| format!("lock={}/{v}", dir.display());
    let mut toks: Vec<String> = params
        .split(',')
        .map(|t| match t.strip_prefix("lock=") {
            Some(v) if !v.is_empty() && !Path::new(v).is_absolute() => at(v),
            _ => t.to_string(),
        })
        .collect();
    if !toks.iter().any(|t| t.starts_with("lock=")) {
        toks.insert(0, at("buffers.lock"));
    }
    toks.join(",")
}

/// Appends the parameter string to an encoded request that has none.
fn with_param(mut req: Vec<u8>, param: &str) -> Vec<u8> {
    let mut len = param.len();
    req.push(0x12);
    while len >= 0x80 {
        req.push((len & 0x7f) as u8 | 0x80);
        len >>= 7;
    }
    req.push(len as u8);
    req.extend_from_slice(param.as_bytes());
    req
}

/// The request kiln makes of the protos of the work directory, with the
/// parameters of the run. kiln is asked for the comments of its built-in files
/// (`--builtin-comments`), which protoc sends a plugin with theirs. A target
/// name that is none is a mistake of the caller.
pub fn request(target: &str, dir: &Path, params: &str) -> Vec<u8> {
    assert!(Target::from_name(target).is_some(), "no target {target}");
    let include = baseline().join("include");
    let proto = dir.join("proto");
    let out = dir.join("request.binpb");
    let kiln = std::env::var_os("KILN").unwrap_or_else(|| "kiln".into());
    let ran = Command::new(&kiln)
        .arg("--builtin-comments")
        .arg(format!("--emit=plugin-request={}", out.display()))
        .arg("-I")
        .arg(&proto)
        .arg("-I")
        .arg(&include)
        .arg(&proto)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}", Path::new(&kiln).display()));
    assert!(
        ran.status.success(),
        "kiln could not compile {}:\n{}{}",
        proto.display(),
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
    let req = io(fs::read(&out), &out);
    let _ = fs::remove_file(&out);
    with_param(req, &with_lock_in(params, dir))
}
