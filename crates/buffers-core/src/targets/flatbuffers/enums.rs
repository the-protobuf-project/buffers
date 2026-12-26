//! Renders enums.

use super::run::Run;
use super::types::width;
use crate::emit::Buf;
use crate::graph::{Enum, EnumValue};

impl Run<'_> {
    /// Renders a proto enum.
    pub fn enum_(&mut self, b: &mut Buf, e: &Enum) {
        b.doc("///", &e.doc);
        let mut attrs = "";
        let mut values: Vec<&EnumValue> = e.values.iter().collect();
        if e.bit_flags {
            attrs = " (bit_flags)";
            b.line("/// Declared (bit_flags), so the AIP-126 zero value is dropped: in a bitmask");
            b.line(
                "/// position 0 is a real bit, and keeping it would make it mean \"unspecified\"",
            );
            b.line("/// for every consumer.");
            values.retain(|v| v.number != 0);
        }
        let open = format!("enum {} : {}{attrs} {{", e.name, width(e.underlying));
        b.block(&open, "}", |b| {
            for (i, v) in values.iter().enumerate() {
                if v.skip {
                    continue;
                }
                b.doc("///", &v.doc);
                // The separator follows the position, not the last value kept.
                let sep = if i + 1 == values.len() { "" } else { "," };
                b.linef(format_args!("{} = {}{sep}", v.name, v.number));
            }
        });
    }
}
