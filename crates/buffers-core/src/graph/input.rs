//! What a build reads: the files of the request in the order it supplied them,
//! each with kiln's graph of it.

use super::oneof_gap::OneofGap;
use kiln_abi::irv1;
use kiln_abi::plugin::Gen;

/// The files of a build, and what the IR lacks.
pub(super) struct Input<'a> {
    /// Every file of the request, in the request's order, with whether the
    /// request asked for its output. It is the request's order and not the
    /// IR's: protogen walks the request.
    pub files: Vec<(&'a irv1::File, bool)>,
    /// The options and comments of oneofs, which the IR lacks.
    pub gap: OneofGap,
}

impl<'a> Input<'a> {
    /// Reads the request of a plugin run.
    pub(super) fn of(g: &'a Gen) -> Result<Input<'a>, String> {
        let ir = g.ir().map_err(|e| e.to_string())?;
        let wanted = &g.request().file_to_generate;
        let mut files = Vec::with_capacity(g.files().len());
        for fd in g.files() {
            let file = ir
                .file(fd.name())
                .ok_or_else(|| format!("kiln's API graph has no file {}", fd.name()))?;
            files.push((file, wanted.iter().any(|w| w == fd.name())));
        }
        Ok(Input {
            files,
            gap: OneofGap::read(g)?,
        })
    }
}
