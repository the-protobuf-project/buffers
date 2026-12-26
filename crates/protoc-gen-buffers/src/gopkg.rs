//! The Go import path rules of protogen, which the Go plugin met through its
//! library and users meet through this plugin. The rules are shared with the
//! command line and live in `buffers_core::gopkg`.

use buffers_core::gopkg::{self, Rules};
use kiln_abi::plugin::Gen;

/// Refuses the request as protogen does, looking at the files to generate and
/// what they import. `mappings` are the user's `M` parameters.
pub(crate) fn check(g: &Gen, mappings: &[(String, String)]) -> Result<(), String> {
    gopkg::check(g, mappings, Rules::PLUGIN)
}
