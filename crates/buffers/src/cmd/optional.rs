//! The compilers `buffers doctor` reports as optional: flatcc, for the C of the
//! flatbuffers target, nanopb_generator, for the nanopb target, and erpcgen, for the
//! erpc target.
//!
//! Each has a table of its own below the first one, and counts as missing only when
//! the `buffers.yaml` in effect asks its target for a language it produces: doctor must
//! not fail a user for a compiler their project never uses.

use crate::config::{self, FILE_NAME};
use crate::tabs::{render, row};
use buffers_langs as langs;
use std::io::Write;

/// One optional compiler, and the words doctor has for it.
struct Optional {
    /// Its key in the tool table.
    key: &'static str,
    /// The target that uses it.
    target: &'static str,
    /// The languages of that target it produces.
    languages: &'static [&'static str],
    /// The heading of its table.
    heading: &'static str,
    /// The last line when it is absent and nothing asks for it.
    excuse: &'static str,
}

/// The optional compilers, in the order they are printed.
const OPTIONAL: [Optional; 3] = [
    Optional {
        key: langs::FLATCC,
        target: "flatbuffers",
        languages: &["c"],
        heading: "FLATBUFFERS LANGUAGE",
        excuse: "flatcc is optional: only flatbuffers C needs it, and buffers.yaml asks for none.",
    },
    Optional {
        key: langs::NANOPB,
        target: langs::NANOPB,
        languages: &["c"],
        heading: "NANOPB LANGUAGE",
        excuse: "nanopb is optional: only the nanopb target needs it, and buffers.yaml asks it for no C.",
    },
    Optional {
        key: langs::ERPC,
        target: langs::ERPC,
        languages: &["c", "python", "java"],
        heading: "ERPC LANGUAGE",
        excuse: "erpcgen is optional: only the erpc target needs it, and buffers.yaml asks it for no language.",
    },
];

/// Whether the `buffers.yaml` in effect (the one in the working directory, as no
/// flag names another) asks the target for one of the languages. No config, or one that does
/// not load, asks for nothing.
fn wants(o: &Optional) -> bool {
    config::load(FILE_NAME).is_ok_and(|cfg| {
        cfg.generate.iter().any(|e| {
            e.target == o.target
                && e.languages
                    .iter()
                    .any(|l| o.languages.contains(&l.as_str()))
        })
    })
}

/// Prints every optional compiler and returns how many are absent and wanted.
pub(super) fn report_optional(out: &mut dyn Write) -> usize {
    OPTIONAL.iter().map(|o| report(out, o, wants(o))).sum()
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
        vec![o.languages.join(", "), tool.clone(), status],
    ];
    let _ = write!(out, "\n{}", render(&rows));
    if installed {
        return 0;
    }
    if let Some(install) = langs::install_for(o.key) {
        let of = match o.languages {
            [one] => format!("{}/{one}", o.target),
            _ => o.target.to_string(),
        };
        let _ = writeln!(out, "\n{of} ({tool}):\n{}", install.detail("  "));
    }
    if wanted {
        return 1;
    }
    let _ = writeln!(out, "\n{}", o.excuse);
    0
}
