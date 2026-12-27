//! Finds kiln, checks its version and runs it once over the inputs.
//!
//! buffers compiles protos by running `kiln --emit=plugin-request`: the request
//! it writes holds the descriptors of every file and kiln's API graph, which is
//! what the message graph is built from. The Go tool compiled in process.

use buffers_langs::{has_directory, program_names};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The oldest kiln that writes what buffers reads.
pub const MIN_VERSION: (u64, u64, u64) = (0, 4, 4);

/// Said when no kiln can be found.
pub const NO_KILN: &str = "kiln is not installed: buffers runs kiln to compile protos. Install it (\"brew install --cask the-protobuf-project/tap/kiln\", or see https://github.com/the-protobuf-project/kiln), or set KILN to its path";

/// The program `name` as a path: itself when it has a directory part, else the
/// first match in the directories of `path`.
fn look_path(name: &str, path: Option<&OsStr>) -> Option<PathBuf> {
    let names = program_names(name);
    if has_directory(name) {
        return names.into_iter().map(PathBuf::from).find(|p| p.is_file());
    }
    std::env::split_paths(path?)
        .flat_map(|d| names.iter().map(move |n| d.join(n)).collect::<Vec<_>>())
        .find(|p| p.is_file())
}

/// The kiln to run, given what `KILN` holds and the search path: the program
/// `KILN` names, or else the first `kiln` on the path.
pub fn locate_in(env: Option<&str>, path: Option<&OsStr>) -> Result<PathBuf, String> {
    match env.filter(|v| !v.is_empty()) {
        Some(v) => look_path(v, path)
            .ok_or_else(|| format!("KILN is {v}, which is no program to run: file not found")),
        None => look_path("kiln", path).ok_or_else(|| NO_KILN.to_string()),
    }
}

/// The kiln to run: the one `KILN` names, or else the one on PATH.
pub fn locate() -> Result<PathBuf, String> {
    locate_in(
        std::env::var("KILN").ok().as_deref(),
        std::env::var_os("PATH").as_deref(),
    )
}

/// The numbers of a version text such as `kiln 0.4.4` or `v0.4.5-rc1`.
pub fn parse_version(text: &str) -> Option<(u64, u64, u64)> {
    let word = text.split_whitespace().last()?.trim_start_matches('v');
    let core = word.split(['-', '+']).next()?;
    let mut n = core.split('.').map(|p| p.parse::<u64>().ok());
    Some((n.next()??, n.next()??, n.next()??))
}

/// Fails with a sentence when the version text is older than [`MIN_VERSION`]. A
/// build from source, `0.0.0-dev`, has no number to compare and is let through.
pub fn check_version(text: &str) -> Result<(), String> {
    let text = text.trim();
    if text.ends_with("0.0.0-dev") {
        return Ok(());
    }
    let (a, b, c) = MIN_VERSION;
    match parse_version(text) {
        Some(v) if v >= MIN_VERSION => Ok(()),
        Some(_) => Err(format!(
            "{text} is too old: buffers needs kiln {a}.{b}.{c} or newer to compile protos; upgrade kiln (\"brew upgrade --cask the-protobuf-project/tap/kiln\")"
        )),
        None => Err(format!(
            "cannot tell the version of kiln from \"{text}\": buffers needs kiln {a}.{b}.{c} or newer"
        )),
    }
}

/// Runs `kiln --version` and refuses a kiln that is too old.
pub fn verify(kiln: &Path) -> Result<(), String> {
    let out = Command::new(kiln)
        .arg("--version")
        .output()
        .map_err(|e| format!("run {}: {e}", kiln.display()))?;
    check_version(&String::from_utf8_lossy(&out.stdout))
}

/// What a failed run of kiln said.
#[derive(Debug, Clone)]
pub struct Failure {
    /// kiln's problems, as it printed them.
    pub said: String,
    /// How the process ended, for a report with nothing in `said`.
    pub status: String,
}

/// What kiln is run over: import roots, then the inputs it compiles, which are
/// files on disk or a descriptor set.
#[derive(Debug, Clone, Default)]
pub struct Job {
    /// The `-I` directories, in lookup order.
    pub roots: Vec<String>,
    /// The paths given to kiln.
    pub inputs: Vec<String>,
}

/// Runs kiln once and returns the encoded plugin request it wrote. `config` is
/// a kiln.yaml to use in place of the one in the working directory, and `out`
/// is where kiln writes the request.
pub fn compile(kiln: &Path, job: &Job, config: &Path, out: &Path) -> Result<Vec<u8>, Failure> {
    let mut cmd = Command::new(kiln);
    cmd.arg("--config").arg(config);
    for r in &job.roots {
        cmd.arg("-I").arg(r);
    }
    cmd.arg(format!("--emit=plugin-request={}", out.display()));
    cmd.args(&job.inputs);
    let ran = cmd.output().map_err(|e| Failure {
        said: String::new(),
        status: format!("run {}: {e}", kiln.display()),
    })?;
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    if !ran.status.success() {
        return Err(Failure {
            said,
            status: ran.status.to_string(),
        });
    }
    std::fs::read(out).map_err(|e| Failure {
        said,
        status: format!("kiln wrote no request: {e}"),
    })
}
