//! The two halves of the capnp Python story staying consistent: reported as
//! needing no generator, and not also offered as a plugin to install.

use crate::generators::{CAPNP_GENERATORS, CAPNP_PLUGINS};
use crate::runtime_loaded;
use crate::runtime_loaded_for;
use crate::tables::has;

/// `python` was once mapped to a `capnpc-python` plugin that does not exist, and
/// the install line offered for it installed an unrelated tool.
#[test]
fn runtime_loaded_is_not_a_generator_claim() {
    let note =
        runtime_loaded("capnp", "python").expect("capnp/python is not reported as runtime-loaded");
    assert!(
        note.contains("capnp.load"),
        "the note does not say how to consume the schema: {note:?}"
    );
    assert!(
        !has(CAPNP_GENERATORS, "python"),
        "python is still mapped to a capnpc plugin"
    );
    for (binary, _) in CAPNP_PLUGINS {
        assert!(
            !binary.contains("python"),
            "{binary} still has an install line, for a plugin that does not exist"
        );
    }
}

/// The listing helper keeps a runtime-loaded language from vanishing out of
/// `buffers doctor`.
#[test]
fn runtime_loaded_for_lists_the_language() {
    assert_eq!(runtime_loaded_for("capnp"), vec!["python".to_string()]);
    assert!(
        runtime_loaded_for("flatbuffers").is_empty(),
        "want none for flatbuffers"
    );
}
