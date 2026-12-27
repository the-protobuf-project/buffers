//! Why a field is not a plain member of the C struct, and what fixes it.

use crate::diag::{Diagnostic, Rule};
use crate::graph::{Field, Kind};

/// The fix for a field of one of Google's own types, which no schema can bound.
const NOT_YOURS: &str = "a schema cannot bound a field of google.protobuf; set the callback in the firmware, or carry the value in a bounded field of your own";

/// What nanopb cannot do with a field as the schema has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Problem {
    /// A single string or bytes field without a size.
    NoSize(Kind),
    /// A list without a number of elements; the text names the kind of list.
    NoCount(&'static str),
    /// A list of strings or bytes with a number of elements and no size of one.
    NoElementSize(Kind),
    /// A list of strings or bytes with neither.
    NoCountOrSize(Kind),
    /// A bounded map whose key or value is a string or bytes without a size.
    LooseEntry(Kind),
    /// A field that would make its message hold itself.
    Cycle,
    /// A proto2 group.
    Group,
    /// A field whose type, named here, is left out of the C code.
    HiddenType(String),
}

/// One value of the kind, in words.
fn one(k: &Kind) -> &'static str {
    if *k == Kind::Bytes {
        "bytes value"
    } else {
        "string"
    }
}

impl Problem {
    /// Whether the field ends as a callback, or holds entries with one.
    pub(super) fn callback(&self) -> bool {
        !matches!(self, Problem::Group | Problem::HiddenType(_))
    }

    /// What is wrong, in a few words, for a comment in the options file.
    pub(super) fn note(&self) -> String {
        match self {
            Problem::NoSize(_) => "no max_len, so a callback".into(),
            Problem::NoCount(_) | Problem::NoCountOrSize(_) => "no max_len, so a callback".into(),
            Problem::NoElementSize(k) => format!("no size for one {}, so a callback", one(k)),
            Problem::LooseEntry(k) => {
                format!("no size for the {} of an entry, so a callback", one(k))
            }
            Problem::Cycle => "the message holds itself here, so a callback".into(),
            Problem::Group => "nanopb has no groups, so it is left out".into(),
            Problem::HiddenType(t) => format!("{t} is left out, and so is this"),
        }
    }

    /// The problem as a sentence.
    fn message(&self) -> String {
        match self {
            Problem::NoSize(k) => format!(
                "this {k} field has no bound, so nanopb makes it a callback that the firmware has to write"
            ),
            Problem::NoCount(what) => format!(
                "this {what} has no bound, so nanopb makes it a callback that the firmware has to write"
            ),
            Problem::NoElementSize(k) => format!(
                "max_len and fixed_len count the elements of a list and nothing gives the size of one {}, so nanopb makes the field a callback that the firmware has to write",
                one(k)
            ),
            Problem::NoCountOrSize(k) => format!(
                "this list of {}s has no bound, so nanopb makes it a callback that the firmware has to write",
                one(k)
            ),
            Problem::LooseEntry(k) => format!(
                "max_len and fixed_len count the entries of a map and nothing gives the size of the {} in one, so nanopb makes that a callback in every entry",
                one(k)
            ),
            Problem::Cycle => {
                "the message holds itself through this field, which a C struct cannot, so nanopb makes the field a callback that the firmware has to write".into()
            }
            Problem::Group => "nanopb has no proto2 groups, so the field is left out of the C struct".into(),
            Problem::HiddenType(t) => {
                format!("its type {t} is left out of nanopb, so the field is left out of the C struct")
            }
        }
    }

    /// What to change in the schema.
    fn hint(&self) -> &'static str {
        match self {
            Problem::NoSize(_) => {
                "set (buffers.v1.field).max_len to the most bytes the field may hold, or fixed_len when it always holds that many"
            }
            Problem::NoCount(_) => {
                "set (buffers.v1.field).max_len to the most elements the field may hold, or fixed_len when it always holds that many"
            }
            Problem::NoElementSize(_) | Problem::NoCountOrSize(_) => {
                "in a new schema, repeat a message whose one field has (buffers.v1.field).max_len; on a field already in use that changes the wire format"
            }
            Problem::LooseEntry(_) => {
                "in a new schema, repeat a message of a bounded key and value; on a field already in use set the callback in the firmware"
            }
            Problem::Cycle => "",
            Problem::Group => {
                "use a message field; on a field already in use that changes the wire format"
            }
            Problem::HiddenType(_) => {
                "leave the field out too, with (buffers.v1.field).skip or its targets, or let the type in"
            }
        }
    }

    /// The warning about the field.
    pub(super) fn diagnostic(&self, f: &Field) -> Diagnostic {
        let mut message = self.message();
        if f.oneof.is_some() && self.callback() {
            message.push_str("; it is in a oneof, where nanopb drops the value when it decodes one, without an error");
        }
        let google = self.callback() && f.node.starts_with("google.protobuf.");
        warning(f, message, if google { NOT_YOURS } else { self.hint() })
    }
}

/// The warning about a oneof arm whose message holds the callback named. nanopb
/// 0.4.9.3 decodes such an arm without an error and never calls the callback.
pub(super) fn lost_arm(f: &Field, callback: &str) -> Diagnostic {
    let message = format!(
        "{callback} is a callback inside this oneof arm, and nanopb drops its value when it decodes one, without an error"
    );
    let hint = "bound that field, or move this one out of the oneof; on a field already in use, see submsg_callback in the documentation of nanopb";
    warning(f, message, hint)
}

/// A warning of the target about a field.
fn warning(f: &Field, message: String, hint: &str) -> Diagnostic {
    Diagnostic {
        rule: Rule::Target,
        node: f.node.clone(),
        message,
        hint: hint.into(),
    }
}
