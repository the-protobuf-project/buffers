//! Records where Cap'n Proto's TypeScript generators stop working, so the run
//! can say so instead of leaving it to `tsc`.
//!
//! Both generators that exist (capnpc-ts and capnp-es) turn a Cap'n Proto import
//! into a TypeScript one by taking the schema's own import path and making it
//! relative: dropping the leading slash and prefixing "./". That path is relative
//! to the schema root, while the file sits wherever capnp put it, the mirrored
//! schema tree. The two agree only at the root, so
//! `sensors/v1/sensors.capnp.d.ts` importing `./buffers/wellknown.capnp.js` finds
//! nothing (TS2307). A single-directory schema is unaffected. Neither the schema
//! nor this crate can correct it: capnp chooses the output path and the generator
//! chooses the import text.

use crate::layout::Group;

/// The advice printed with the warning, one wording for `buffers doctor` and the
/// README to quote.
const CAPNP_TS_HINT: &str = "keep the schema to one directory, or take TypeScript from the \
FlatBuffers target, whose --ts output resolves across a nested tree";

/// Reports whether a language name is one of TypeScript's spellings.
fn is_type_script(lang: &str) -> bool {
    matches!(lang.to_lowercase().as_str(), "ts" | "typescript")
}

/// Reports whether a capnp TypeScript run will emit imports that do not resolve,
/// which is the case as soon as any schema file sits below the schema root.
///
/// The check is per directory rather than per import because a group does not
/// carry the file's imports.
pub fn capnp_typescript_nested_imports(target: &str, lang: &str, groups: &[Group]) -> bool {
    if target != "capnp" || !is_type_script(lang) {
        return false;
    }
    groups
        .iter()
        .any(|g| !g.dir.is_empty() && !g.files.is_empty())
}

/// Explains what breaks and what to do instead.
pub fn capnp_typescript_hint() -> &'static str {
    CAPNP_TS_HINT
}
