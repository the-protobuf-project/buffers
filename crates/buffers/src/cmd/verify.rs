//! `buffers verify`: fails if regenerating would move a field's target slot.

use super::difflock::diff_locks;
use crate::config;
use crate::goio;
use crate::pipeline::Pipeline;
use buffers_core::ledger::{Lock, parse_lock};
use std::io::{ErrorKind, Write};

/// Rebuilds the ledger from the current protos and compares it to the committed
/// one, printing what moved.
pub fn run<P: Pipeline>(
    pipeline: &P,
    config_path: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), String> {
    let cfg = config::load(config_path).map_err(|e| e.to_string())?;
    if cfg.lock.is_empty() {
        return Err("this config disables the ordinal ledger (lock: is empty), so there is nothing to verify.\n    Set `lock: buffers.lock` and commit the file to make slot stability checkable".to_string());
    }
    let committed = match std::fs::read(&cfg.lock) {
        Ok(data) => data,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            return Err(format!(
                "{} does not exist yet — run `buffers generate` and commit it",
                cfg.lock
            ));
        }
        Err(e) => return Err(goio::read_error(&cfg.lock, &e)),
    };
    let before = parse_lock(&committed, &cfg.lock)?;
    let model = pipeline.build(&cfg)?;
    let after = pipeline.lock(&model).unwrap_or_else(Lock::new);
    if after.equal(&before) {
        let _ = writeln!(out, "{} is up to date", cfg.lock);
        return Ok(());
    }
    let _ = writeln!(err, "{} is out of date.\n", cfg.lock);
    for line in diff_locks(&before, &after) {
        let _ = writeln!(err, "  {line}");
    }
    let _ = writeln!(err, "\nRun `buffers generate` and commit the result.");
    Err("the ordinal ledger would change".to_string())
}
