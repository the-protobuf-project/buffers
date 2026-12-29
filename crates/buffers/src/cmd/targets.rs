//! `buffers targets`: what can be emitted, and which toolchains are installed.

use super::langtable::{TARGETS, languages};
use crate::tabs::{render, row};
use buffers_langs as langs;
use std::io::Write;

/// The text after the first table.
const NOTE: &str = "
ros and wire have no standalone compiler by design: rosidl generates from a .msg
during a colcon build, and Wire generates from .proto during a Gradle build. In
both cases the build system owns the invocation, so buffers emits the definitions
and the wiring and stops there.

Cap'n Proto ships only its C++ generator. Every other language is a separate
capnpc-<lang> binary you install; the list below shows which are on PATH.";

/// What a target emits when it has no schema extension.
fn schema_kind(target: &str) -> &'static str {
    match target {
        "ros" => ".msg/.srv",
        "wire" => ".gradle.kts",
        _ => "",
    }
}

/// The toolchain column of one target.
fn toolchain(target: &str) -> String {
    let (tool, driveable, installed) = langs::available(target);
    match (driveable, installed) {
        (true, true) => format!("{tool} (installed)"),
        (true, false) => format!("{tool} (NOT on PATH — run: buffers doctor)"),
        _ => "n/a — driven by the consuming build".to_string(),
    }
}

/// The line about C, which flatc cannot produce: flatcc does, for the flatbuffers
/// target only.
fn c_note() -> String {
    let (tool, _, installed) = langs::available(langs::FLATCC);
    let state = if installed {
        "installed".to_string()
    } else {
        "NOT on PATH — run: buffers doctor".to_string()
    };
    format!(
        "flatbuffers C is compiled by {tool}, because flatc has no C generator: {tool} ({state})"
    )
}

/// The line about a target that the table does not have; `where_` says where its code runs.
fn extra_note(target: &str, where_: &str) -> String {
    let (tool, _, installed) = langs::available(target);
    let state = if installed {
        "installed"
    } else {
        "NOT on PATH — run: buffers doctor"
    };
    let (ext, list) = (langs::extension(target), languages(target).join(", "));
    format!("{target} is a target too: it emits {ext}, for {list} {where_}: {tool} ({state})")
}

/// Prints the target table and the Cap'n Proto generator table.
pub fn run(out: &mut dyn Write) -> Result<(), String> {
    let mut rows = vec![row(&["TARGET", "SCHEMA", "TOOLCHAIN", "LANGUAGES"])];
    for name in TARGETS {
        let ext = langs::extension(name);
        let ext = if ext.is_empty() {
            schema_kind(name)
        } else {
            ext
        };
        rows.push(vec![
            name.to_string(),
            ext.to_string(),
            toolchain(name),
            languages(name).join(", "),
        ]);
    }
    let _ = write!(out, "{}", render(&rows));
    let _ = writeln!(out, "\n{}", c_note());
    let _ = writeln!(out, "{}", extra_note(langs::NANOPB, "on microcontrollers"));
    let calls = "that calls from one chip to another";
    let _ = writeln!(out, "{}", extra_note(langs::ERPC, calls));
    let _ = writeln!(out, "{NOTE}");

    let mut rows = vec![row(&["CAPNP GENERATOR", "STATUS", "INSTALL"])];
    for lang in langs::capnp_languages() {
        let (binary, install, installed) = langs::capnp_generator(&lang);
        let (status, install) = if installed {
            ("installed", String::new())
        } else {
            ("not installed", install)
        };
        rows.push(vec![
            format!("{lang} ({binary})"),
            status.to_string(),
            install,
        ]);
    }
    let _ = write!(out, "\n{}", render(&rows));
    Ok(())
}
