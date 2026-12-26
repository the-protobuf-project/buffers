//! The recorded runs of a baseline case: what each run of the Go tool printed
//! and wrote, which is what the graph's ledger and diagnostics must agree with.

use super::cases::baseline;
use std::fs;
use std::path::PathBuf;

/// One recorded protoc run of a case.
pub struct Run {
    /// The case.
    pub case: String,
    /// The name of the run.
    pub name: String,
    /// The `strict=` parameter, empty when the run gave none.
    pub strict: String,
    /// The exit code the Go tool gave.
    pub exit: i32,
    /// What it printed on stderr.
    pub stderr: String,
    /// The ledger it left behind, when it left one.
    pub lock_after: Option<String>,
}

/// The ledger the case starts from, or empty when it has none.
pub fn lock_of(case: &str) -> String {
    let p = baseline()
        .join("cases")
        .join(case)
        .join("files/buffers.lock");
    if p.is_file() {
        p.to_string_lossy().into_owned()
    } else {
        String::new()
    }
}

/// The protoc runs of a case that this graph can be compared on: those whose
/// parameters are plain `key=value` pairs and that leave the ledger switched on.
pub fn runs(case: &str) -> Vec<Run> {
    let dir: PathBuf = baseline().join("cases").join(case);
    let Ok(text) = fs::read_to_string(dir.join("runs")) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in text.lines() {
        let mut it = line.splitn(3, ' ');
        let (Some(name), Some("protoc"), Some(params)) = (it.next(), it.next(), it.next()) else {
            continue;
        };
        let pairs: Vec<&str> = params.split(',').collect();
        if pairs.iter().any(|p| !p.contains('=')) || pairs.contains(&"lock=") {
            continue;
        }
        let strict = pairs
            .iter()
            .find_map(|p| p.strip_prefix("strict="))
            .unwrap_or("");
        let run = baseline().join("expected").join(case).join(name);
        let Ok(exit) = fs::read_to_string(run.join("exit")) else {
            continue;
        };
        out.push(Run {
            case: case.to_string(),
            name: name.to_string(),
            strict: strict.to_string(),
            exit: exit.trim().parse().unwrap_or(-1),
            stderr: fs::read_to_string(run.join("stderr")).unwrap_or_default(),
            lock_after: fs::read_to_string(run.join("lock.after")).ok(),
        });
    }
    out
}
