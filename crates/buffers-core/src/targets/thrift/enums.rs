//! Renders a proto enum: a Thrift enum is a named set of i32 constants, so the
//! proto value is emitted verbatim rather than the derived ordinal.

use super::docs::doc;
use super::names::{ident, type_name};
use super::run::Run;
use crate::emit::Buf;
use crate::graph::{Enum, IntWidthExt};

impl Run<'_> {
    /// Renders one enum and its values.
    pub(super) fn enum_(&mut self, b: &mut Buf, e: &Enum) {
        let mut notes = Vec::new();
        if e.underlying.bits() != 32 {
            notes.push(format!(
                "(buffers.v1.enumeration).underlying asked for {} bits. A \
                 Thrift enum is always i32, with no way to declare otherwise; the narrowing is honoured \
                 by the FlatBuffers target.",
                e.underlying.bits()
            ));
        }
        if e.bit_flags {
            notes.push(
                "Declared (bit_flags). Thrift has no bitmask enum; the values are \
                 emitted as ordinary constants and a reader must not treat them as bit positions."
                    .to_string(),
            );
        }
        doc(b, &e.doc, &notes);

        let open = format!("enum {} {{", type_name(&e.node, &e.package));
        b.block(&open, "}", |b| {
            for v in &e.values {
                if v.skip {
                    b.line(&format!(
                        "# {} = {} is excluded from this target.",
                        v.name, v.number
                    ));
                    continue;
                }
                doc(b, &v.doc, &[]);
                b.line(&format!("{} = {}", ident(&v.name), v.number));
            }
        });
    }
}
