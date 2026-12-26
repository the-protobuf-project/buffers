//! Covers the languages where the emitted schema is already the deliverable and
//! there is nothing to compile.
//!
//! Cap'n Proto's Python support is the case: pycapnp does not generate code, it
//! wraps the C++ library and parses the schema when the program starts
//! (`capnp.load("sensors/v1/sensors.capnp")`). Without this the behaviour was
//! worse than unsupported: `capnp compile -o python` looks for a
//! `capnpc-python` plugin, and the install line offered was `pip install
//! pycapnp`, which installs an internal tool and never that binary.

use crate::tables::get;

/// Names the target and language pairs whose "generation" is the consumer loading
/// the schema at run time, with the explanation to print.
pub(crate) const RUNTIME_LOADED: &[(&str, &str)] = &[(
    "capnp/python",
    "pycapnp loads the .capnp at run time rather than generating code, so the \
emitted schema is the whole deliverable: `capnp.load(\"<path>.capnp\")`",
)];

/// Reports whether a language consumes the emitted schema directly, and the note
/// explaining how.
pub fn runtime_loaded(target: &str, lang: &str) -> Option<&'static str> {
    get(RUNTIME_LOADED, &format!("{target}/{lang}"))
}

/// Lists a target's runtime-loaded languages, sorted, so a listing can say the
/// language is reachable rather than leave it out.
pub fn runtime_loaded_for(target: &str) -> Vec<String> {
    let mut out: Vec<String> = RUNTIME_LOADED
        .iter()
        .filter_map(|(k, _)| k.split_once('/'))
        .filter(|(t, _)| *t == target)
        .map(|(_, lang)| lang.to_string())
        .collect();
    out.sort();
    out
}
