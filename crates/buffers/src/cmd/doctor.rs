//! `buffers doctor`: what is missing on this machine, and what to type to fix it.

use crate::config::{self, FILE_NAME};
use crate::tabs::{render, row};
use buffers_langs as langs;
use std::io::Write;

/// Go's name for the operating system.
fn goos() -> &'static str {
    match std::env::consts::OS {
        "macos" => "darwin",
        other => other,
    }
}

/// Go's name for the processor architecture.
fn goarch() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        "x86" => "386",
        "powerpc64" => "ppc64",
        other => other,
    }
}

/// Prints the report. With `strict`, anything missing is an error.
pub fn run(strict: bool, out: &mut dyn Write) -> Result<(), String> {
    let missing = report_tools(out) + report_flatcc(out, wants_c()) + report_capnp_plugins(out);
    if missing == 0 {
        let _ = writeln!(out, "\nEverything buffers can drive is installed.");
        return Ok(());
    }
    if strict {
        return Err(format!("{missing} compiler(s) missing"));
    }
    Ok(())
}

/// Prints one row per target compiler and returns how many are absent.
fn report_tools(out: &mut dyn Write) -> usize {
    let _ = write!(out, "platform: {}/{}", goos(), goarch());
    let manager = langs::manager();
    if !manager.is_empty() {
        let _ = write!(out, "   package manager: {manager}");
    }
    let _ = writeln!(out);

    let mut rows = vec![row(&["TARGET", "COMPILER", "STATUS"])];
    let mut missing = Vec::new();
    for target in langs::targets() {
        let (tool, _, installed) = langs::available(&target);
        let status = if installed {
            match langs::version(&target) {
                v if v.is_empty() => "ok".to_string(),
                v => format!("ok — {v}"),
            }
        } else {
            missing.push(target.clone());
            "NOT INSTALLED".to_string()
        };
        rows.push(vec![target, tool, status]);
    }
    rows.push(row(&[
        "ros",
        "—",
        "driven by colcon in the consuming build",
    ]));
    rows.push(row(&[
        "wire",
        "—",
        "driven by Gradle in the consuming build",
    ]));
    let _ = write!(out, "\n{}", render(&rows));

    for target in &missing {
        let Some(install) = langs::install_for(target) else {
            continue;
        };
        let (binary, _, _) = langs::available(target);
        let _ = writeln!(out, "\n{target} ({binary}):\n{}", install.detail("  "));
    }
    missing.len()
}

/// Whether the `buffers.yaml` in effect (the one in the working directory, as no
/// flag names another) asks for C on the flatbuffers target. No config, or one
/// that does not load, asks for nothing: doctor must not fail a user for a
/// compiler their project never uses.
fn wants_c() -> bool {
    config::load(FILE_NAME).is_ok_and(|cfg| {
        cfg.generate
            .iter()
            .any(|e| e.target == "flatbuffers" && e.languages.iter().any(|l| l == "c"))
    })
}

/// Prints the compiler that gives the flatbuffers target its C, and returns 1 when
/// it is absent and `wanted`. It has a table of its own: flatc cannot produce C, so
/// flatcc is a second compiler of the same target, needed only for that language.
/// Absent and not wanted, it is shown as optional and not counted.
fn report_flatcc(out: &mut dyn Write, wanted: bool) -> usize {
    let (tool, _, installed) = langs::available(langs::FLATCC);
    let status = match (installed, langs::version(langs::FLATCC)) {
        (false, _) if wanted => "NOT INSTALLED".to_string(),
        (false, _) => "NOT INSTALLED (optional)".to_string(),
        (true, v) if v.is_empty() => "ok".to_string(),
        (true, v) => format!("ok — {v}"),
    };
    let rows = vec![
        row(&["FLATBUFFERS LANGUAGE", "COMPILER", "STATUS"]),
        vec!["c".to_string(), tool.clone(), status],
    ];
    let _ = write!(out, "\n{}", render(&rows));
    if installed {
        return 0;
    }
    if let Some(install) = langs::install_for(langs::FLATCC) {
        let _ = writeln!(out, "\nflatbuffers/c ({tool}):\n{}", install.detail("  "));
    }
    if wanted {
        return 1;
    }
    let _ = writeln!(
        out,
        "\nflatcc is optional: only flatbuffers C needs it, and buffers.yaml asks for none."
    );
    0
}

/// Prints the per-language Cap'n Proto generators and returns how many are absent.
fn report_capnp_plugins(out: &mut dyn Write) -> usize {
    if !langs::available("capnp").2 {
        return 0;
    }
    let mut rows = vec![row(&["CAPNP GENERATOR", "BINARY", "STATUS", "INSTALL"])];
    let mut missing = 0;
    for lang in langs::capnp_languages() {
        let (binary, install, installed) = langs::capnp_generator(&lang);
        let (status, install) = if installed {
            ("ok", String::new())
        } else {
            missing += 1;
            ("NOT INSTALLED", install)
        };
        rows.push(vec![lang, binary, status.to_string(), install]);
    }
    let _ = write!(out, "\n{}", render(&rows));
    let _ = writeln!(
        out,
        "\nA missing capnp generator only matters for the language it produces; the\nschema is emitted either way."
    );
    for lang in langs::runtime_loaded_for("capnp") {
        let note = langs::runtime_loaded("capnp", &lang).unwrap_or("");
        let _ = writeln!(out, "\n{lang} needs no generator at all: {note}");
    }
    missing
}
