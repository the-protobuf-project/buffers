//! The records FlatBuffers does not have and proto assumes.
//!
//! `google.protobuf.Timestamp`, `Duration`, `Any` and `Empty` live in files this
//! module does not own, so they are substituted with records in a namespace
//! this plugin owns, written once into a shared prelude file and included by
//! any schema that needs one. The field layouts match the proto definitions.

use super::run::Run;
use crate::emit::Buf;

/// Where the substituted records live. It is deliberately not
/// `google.protobuf`: these are this plugin's renderings, not Google's schema.
pub const PRELUDE_NAMESPACE: &str = "buffers.wellknown";

/// Where the prelude is written, relative to the output directory.
pub const PRELUDE_PATH: &str = "buffers/wellknown.fbs";

/// One substituted record, in the order the prelude lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Prelude {
    /// Substitutes `google.protobuf.Timestamp`.
    Timestamp,
    /// Substitutes `google.protobuf.Duration`.
    Duration,
    /// Substitutes `google.protobuf.Empty`.
    Empty,
    /// Substitutes `google.protobuf.Any`.
    Any,
}

impl Prelude {
    /// The record definition.
    fn body(self) -> &'static str {
        match self {
            Prelude::Timestamp => TIMESTAMP,
            Prelude::Duration => DURATION,
            Prelude::Empty => EMPTY,
            Prelude::Any => ANY,
        }
    }
}

/// The Timestamp record.
const TIMESTAMP: &str =
    "// Timestamp is google.protobuf.Timestamp: seconds since the Unix epoch plus a
// nanosecond adjustment. A struct, because the proto definition is frozen and
// both fields are always present.
struct Timestamp {
  seconds:long;
  nanos:int;
}";

/// The Duration record.
const DURATION: &str =
    "// Duration is google.protobuf.Duration: a signed span. A struct, for the same
// reason Timestamp is.
struct Duration {
  seconds:long;
  nanos:int;
}";

/// The Empty record.
const EMPTY: &str = "// Empty is google.protobuf.Empty. A table rather than a struct because a
// FlatBuffers struct may not be empty, and because a method returning Empty today
// may return something later — a table can grow a field, a struct cannot.
table Empty {}";

/// The Any record.
const ANY: &str =
    "// Any is google.protobuf.Any: a type URL and an opaque payload. The payload stays
// opaque here — resolving it needs a descriptor pool, which a FlatBuffers reader
// does not have.
table Any {
  type_url:string;
  value:[ubyte];
}";

impl Run<'_> {
    /// Records that a rendering reached for a substituted record, so the prelude
    /// holds exactly what is used.
    pub fn need_prelude(&mut self, p: Prelude) {
        self.needed.insert(p);
        self.file_needs.insert(p);
    }

    /// Renders the shared file, or none when nothing needed it.
    pub fn prelude(&self) -> Option<String> {
        if self.needed.is_empty() {
            return None;
        }
        let mut b = Buf::new();
        b.raw(&self.banner(PRELUDE_PATH));
        b.line("");
        b.linef(format_args!("namespace {PRELUDE_NAMESPACE};"));
        for p in &self.needed {
            b.line("");
            for line in p.body().split('\n') {
                b.line(line);
            }
        }
        Some(String::from_utf8_lossy(&b.bytes()).into_owned())
    }
}
