//! The compilers `buffers doctor` reports as optional: flatcc, for the C of the
//! flatbuffers target, and nanopb_generator, for the nanopb target.
//!
//! Each has a table of its own below the first one, and counts as missing only when
//! the `buffers.yaml` in effect asks for C on its target: doctor must not fail a
//! user for a compiler their project never uses.

use crate::config::{self, FILE_NAME};
use crate::tabs::{render, row};
use buffers_langs as langs;
use std::io::Write;

/// One optional compiler, and the words doctor has for it.
struct Optional {
    /// Its key in the tool table.
    key: &'static str,
    /// The target that uses it, for C.
    target: &'static str,
    /// The heading of its table.
    heading: &'static str,
    /// The last line when it is absent and nothing asks for it.
    excuse: &'static str,
}

/// The optional compilers, in the order they are printed.
const OPTIONAL: [Optional; 2] = [
    Optional {
        key: langs::FLATCC,
        target: "flatbuffers",
        heading: "FLATBUFFERS LANGUAGE",
        excuse: "flatcc is optional: only flatbuffers C needs it, and buffers.yaml asks for none.",
    },
    Optional {
        key: langs::NANOPB,
        target: langs::NANOPB,
        heading: "NANOPB LANGUAGE",
        excuse: "nanopb is optional: only the nanopb target needs it, and buffers.yaml asks it for no C.",
    },
];

/// Whether the `buffers.yaml` in effect (the one in the working directory, as no
/// flag names another) asks for C on the target. No config, or one that does not
/// load, asks for nothing.
fn wants_c(target: &str) -> bool {
    config::load(FILE_NAME).is_ok_and(|cfg| {
        cfg.generate
            .iter()
            .any(|e| e.target == target && e.languages.iter().any(|l| l == "c"))
    })
}

/// Prints every optional compiler and returns how many are absent and wanted.
pub(super) fn report_optional(out: &mut dyn Write) -> usize {
    OPTIONAL
        .iter()
        .map(|o| report(out, o, wants_c(o.target)))
        .sum()
}

/// Prints one optional compiler, and returns 1 when it is absent and `wanted`.
fn report(out: &mut dyn Write, o: &Optional, wanted: bool) -> usize {
    let (tool, _, installed) = langs::available(o.key);
    let status = match (installed, langs::version(o.key)) {
        (false, _) if wanted => "NOT INSTALLED".to_string(),
        (false, _) => "NOT INSTALLED (optional)".to_string(),
        (true, v) if v.is_empty() => "ok".to_string(),
        (true, v) => format!("ok — {v}"),
    };
    let rows = vec![
        row(&[o.heading, "COMPILER", "STATUS"]),
        vec!["c".to_string(), tool.clone(), status],
    ];
    let _ = write!(out, "\n{}", render(&rows));
    if installed {
        return 0;
    }
    if let Some(install) = langs::install_for(o.key) {
        let _ = writeln!(out, "\n{}/c ({tool}):\n{}", o.target, install.detail("  "));
    }
    if wanted {
        return 1;
    }
    let _ = writeln!(out, "\n{}", o.excuse);
    0
}
