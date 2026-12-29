//! The install lines: the one command for the detected manager, a docs fallback,
//! and the pairing of detection with recipes.

use crate::install::{MANAGER_BINARIES, MANAGERS};
use crate::tables::get;
use crate::tools::tools;
use crate::{Install, manager};
use std::collections::BTreeMap;

/// Builds an install value over a few recipes.
fn install(by: &[(&str, &str)], notes: &[&str]) -> Install {
    Install {
        docs: "https://example.invalid/install".to_string(),
        by: by
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect::<BTreeMap<_, _>>(),
        notes: notes.iter().map(|n| (*n).to_string()).collect(),
    }
}

/// The message names the one command this machine takes, not a menu.
#[test]
fn install_line_prefers_the_detected_manager() {
    let m = manager();
    if m.is_empty() {
        println!("skipped: no recognized package manager on this machine");
        return;
    }
    let got = install(&[(m, "the right command")], &[]).line();
    assert_eq!(
        got, "the right command",
        "line() = {got:?}, want the detected manager's command"
    );
}

/// A machine with no recipe gets a link, not a command invented for a manager that
/// may not name the package that way.
#[test]
fn install_line_falls_back_to_docs() {
    let got = install(&[("nonesuch", "x")], &[]).line();
    assert!(
        got.contains("https://example.invalid/install"),
        "line() = {got:?}, want the docs URL"
    );
}

/// The extra package people miss travels with the command.
#[test]
fn install_detail_carries_notes() {
    let got = install(&[(manager(), "install it")], &["and the -dev package too"]).detail("  ");
    assert!(
        got.contains("and the -dev package too"),
        "detail() dropped the note:\n{got}"
    );
    for line in got.split('\n') {
        assert!(
            line.starts_with("  "),
            "detail() line is not indented: {line:?}"
        );
    }
}

/// Keeps the detection and the recipes from drifting apart: detecting apt and then
/// having nothing to say about it is worse than not detecting it.
#[test]
fn every_tool_has_a_recipe_for_every_manager_we_detect() {
    let mut detectable: Vec<&str> = MANAGERS
        .iter()
        .flat_map(|(_, list)| list.iter().copied())
        .collect();
    detectable.sort_unstable();
    detectable.dedup();
    for (target, tool) in tools() {
        // flatcc is packaged by Homebrew alone among the managers detected here; on
        // the others the line is the project page, and no recipe is invented. nanopb
        // has a note about PyPI there, because the other packages were not tried.
        // erpcgen is in none of them.
        let packaged_everywhere = ![crate::ERPC, crate::FLATCC, crate::NANOPB].contains(target);
        for name in detectable.iter().filter(|_| packaged_everywhere) {
            assert!(
                tool.install.by.contains_key(*name),
                "{target}: no install recipe for {name:?}, which the detector can report"
            );
        }
        assert!(
            !tool.install.docs.is_empty(),
            "{target}: no docs URL to fall back to"
        );
    }
}

/// A manager listed for an OS can actually be looked for.
#[test]
fn manager_binaries_cover_every_manager() {
    for (goos, list) in MANAGERS {
        for name in *list {
            assert!(
                get(MANAGER_BINARIES, name).is_some_and(|b| !b.is_empty()),
                "{goos} lists {name:?}, which has no binary to look up"
            );
        }
    }
}
