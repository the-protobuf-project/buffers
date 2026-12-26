//! Maps a language to the flag or plugin that produces it, and reports what a
//! missing one costs.
//!
//! flatc has every backend built in, so a language it lists is a language it can
//! produce. Cap'n Proto ships only its C++ generator; every other language is a
//! separate capnpc-<lang> binary, so appearing here is a claim that the schema
//! suits that generator, not that the generator is present.

use crate::error::{Error, go_quote};
use crate::fsx::look_path;
use crate::request::Request;
use crate::tables::get;
use crate::thriftgen::{thrift_generator_names, thrift_generators};
use crate::tools::tools;

/// Maps a language to flatc's generator flag.
pub(crate) const FLATC_FLAGS: &[(&str, &str)] = &[
    ("cpp", "--cpp"),
    ("c++", "--cpp"),
    ("csharp", "--csharp"),
    ("dart", "--dart"),
    ("go", "--go"),
    ("java", "--java"),
    ("kotlin", "--kotlin"),
    // Kotlin Multiplatform, for a shared module targeting JVM and native at once.
    ("kotlin-kmp", "--kotlin-kmp"),
    ("lobster", "--lobster"),
    ("lua", "--lua"),
    ("nim", "--nim"),
    ("php", "--php"),
    ("python", "--python"),
    ("rust", "--rust"),
    ("swift", "--swift"),
    ("ts", "--ts"),
    ("typescript", "--ts"),
];

/// Maps a language to the capnpc plugin that produces it. Only c++ ships with
/// Cap'n Proto; every other entry is an executable capnp looks up on PATH as
/// capnpc-<name>. Kotlin uses capnproto-java's output over JVM interop.
pub(crate) const CAPNP_GENERATORS: &[(&str, &str)] = &[
    ("c++", "c++"),
    ("cpp", "c++"),
    ("go", "go"),
    ("rust", "rust"),
    ("java", "java"),
    ("kotlin", "java"),
    ("ts", "ts"),
    ("typescript", "ts"),
    ("csharp", "csharp"),
];

/// Keys of `CAPNP_GENERATORS` that name a generator another key already names.
/// They are skipped when the set is listed: one binary shown twice reads as two
/// things to install.
pub(crate) const CAPNP_SPELLING_ALIASES: &[&str] = &["cpp", "typescript"];

/// Gives the install line for each generator that does not ship with Cap'n
/// Proto, keyed by the capnpc-<name> binary capnp will look for.
pub(crate) const CAPNP_PLUGINS: &[(&str, &str)] = &[
    (
        "capnpc-go",
        "go install capnproto.org/go/capnp/v3/capnpc-go@latest",
    ),
    ("capnpc-rust", "cargo install capnpc"),
    (
        "capnpc-java",
        "see https://github.com/capnproto/capnproto-java",
    ),
    ("capnpc-ts", "npm install -g capnpc-ts"),
    (
        "capnpc-csharp",
        "see https://github.com/c80k/capnproto-dotnet",
    ),
];

/// Reports a missing capnp language plugin, or a thrift generator this thrift
/// lacks, before the compiler is run.
pub(crate) fn check_generator(r: &Request) -> Result<(), Error> {
    if r.target == "thrift" {
        return check_thrift_generator(r);
    }
    if r.target != "capnp" {
        return Ok(());
    }
    let Some(generator) = get(CAPNP_GENERATORS, &r.language) else {
        return Ok(());
    };
    if generator == "c++" {
        return Ok(());
    }
    let binary = format!("capnpc-{generator}");
    if look_path(&binary).is_some() {
        return Ok(());
    }
    let install =
        get(CAPNP_PLUGINS, &binary).unwrap_or("no install line is recorded for this generator");
    Err(Error::new(format!(
        "{binary} is not on PATH, and capnp needs it to produce {}.\n\
         \x20   Cap'n Proto ships only the C++ generator; every other language is a separate plugin.\n\
         \x20   install: {install}",
        r.language
    )))
}

/// Reports whether a target has a compiler this crate can drive, and whether it
/// is installed: the binary name, drivable, installed.
pub fn available(target: &str) -> (String, bool, bool) {
    match tools().get(target) {
        None => (String::new(), false, false),
        Some(t) => (t.binary.to_string(), true, look_path(t.binary).is_some()),
    }
}

/// Lists the languages capnp can generate, in a stable order.
pub fn capnp_languages() -> Vec<String> {
    let mut out: Vec<String> = CAPNP_GENERATORS
        .iter()
        .filter(|(lang, _)| !CAPNP_SPELLING_ALIASES.contains(lang))
        .map(|(lang, _)| (*lang).to_string())
        .collect();
    out.sort();
    out
}

/// Reports the binary that produces a language, the line to install it, and
/// whether it is already on PATH. c++ reports as installed whenever capnp is.
pub fn capnp_generator(lang: &str) -> (String, String, bool) {
    let Some(generator) = get(CAPNP_GENERATORS, lang) else {
        return (String::new(), String::new(), false);
    };
    if generator == "c++" {
        return (
            "built into capnp".to_string(),
            String::new(),
            look_path("capnp").is_some(),
        );
    }
    let binary = format!("capnpc-{generator}");
    let install = get(CAPNP_PLUGINS, &binary).unwrap_or("").to_string();
    let installed = look_path(&binary).is_some();
    (binary, install, installed)
}

/// Reports a generator this thrift does not have, naming the version in hand and
/// listing what it offers; an empty probe lets thrift answer for itself.
fn check_thrift_generator(r: &Request) -> Result<(), Error> {
    let have = thrift_generators();
    if have.is_empty() || have.contains(&r.language) {
        return Ok(());
    }
    Err(Error::new(format!(
        "this thrift has no {} generator.\n\
         \x20   Thrift's generator set changes between releases \u{2014} 0.24 dropped swift and added mmd, \
         for one \u{2014} so a language missing here may exist in another version.\n\
         \x20   this build offers: {}",
        go_quote(&r.language),
        thrift_generator_names().join(", ")
    )))
}
