//! Walks enums, and rejects a declared integer width that cannot hold every
//! value rather than letting a downstream compiler truncate it.

use super::builder::{Builder, Cx, Res, opt};
use super::helpers::doc_of;
use super::width::IntWidthExt;
use super::{Enum, EnumValue};
use crate::diag::{Diagnostic, Rule};
use crate::ledger::{OrdinalSource, or_default};
use crate::options::AnnotationReader;
use kiln_abi::irv1;

/// The part of a full name after its last dot.
pub(super) fn last_segment(full: &str) -> &str {
    full.rsplit('.').next().unwrap_or(full)
}

impl Builder<'_> {
    /// Walks one enum and its values, indexes it, and returns its full name.
    pub(super) fn enum_(&mut self, e: &irv1::Enum, cx: &Cx) -> Res<String> {
        let full = e.node.name.clone();
        let opts = opt(self.anno.read_enum(&e.node.options))?;
        let doc = |c: &str| {
            if cx.generate {
                doc_of(c)
            } else {
                String::new()
            }
        };
        let mut values = Vec::with_capacity(e.values.len());
        for v in &e.values {
            let vopts = opt(self.anno.read_enum_value(&v.node.options))?;
            values.push(EnumValue {
                node: v.node.name.clone(),
                name: last_segment(&v.node.name).to_string(),
                number: v.number,
                ordinal: vopts.ordinal,
                ordinal_source: OrdinalSource::Derived,
                doc: doc(&v.node.comment),
                skip: vopts.skip,
            });
        }
        let enum_ = Enum {
            node: full.clone(),
            name: last_segment(&full).to_string(),
            package: cx.package.to_string(),
            file: cx.path.to_string(),
            doc: doc(&e.node.comment),
            underlying: opts.underlying,
            bit_flags: opts.bit_flags,
            skip: opts.skip,
            values,
        };
        if cx.generate {
            self.check_enum_width(&enum_);
        }
        self.owner.insert(full.clone(), cx.path.to_string());
        self.enums.insert(full.clone(), enum_);
        Ok(full)
    }

    /// Rejects a declared width that cannot hold every value, rather than
    /// letting flatc truncate it into a different enum.
    fn check_enum_width(&mut self, e: &Enum) {
        let (lo, hi) = e.underlying.range();
        for v in &e.values {
            let n = i64::from(v.number);
            if n < lo || n > hi {
                let d = Diagnostic {
                    rule: Rule::Target,
                    node: v.node.clone(),
                    message: format!(
                        "value {} does not fit the declared underlying width ({}-bit, {} to {})",
                        v.number,
                        e.underlying.bits(),
                        lo,
                        hi
                    ),
                    hint: format!(
                        "widen {}, or renumber the value",
                        or_default(&self.vocab.enum_underlying, "the declared underlying width")
                    ),
                };
                self.report(d);
            }
        }
    }
}
