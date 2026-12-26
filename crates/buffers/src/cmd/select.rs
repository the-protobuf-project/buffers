//! Picks the config entries a `--target` names.

use crate::config::{Config, Entry};
use std::collections::BTreeSet;

/// Narrows the config's entries to those named by `only`; no names keeps all.
///
/// A name matches the first entry of that target only, and a name that matched
/// nothing fails the run, naming every such target in sorted order.
pub fn select_entries(cfg: &Config, only: &[String]) -> Result<Vec<Entry>, String> {
    if only.is_empty() {
        return Ok(cfg.generate.clone());
    }
    let mut want: BTreeSet<&str> = only.iter().map(String::as_str).collect();
    let mut out = Vec::new();
    for e in &cfg.generate {
        if want.remove(e.target.as_str()) {
            out.push(e.clone());
        }
    }
    if !want.is_empty() {
        let missing: Vec<&str> = want.into_iter().collect();
        return Err(format!(
            "no generate entry for target(s): {}",
            missing.join(", ")
        ));
    }
    Ok(out)
}
