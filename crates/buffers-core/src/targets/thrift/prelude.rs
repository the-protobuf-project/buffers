//! The records Thrift does not have and proto assumes: stand-ins for the
//! `google.protobuf` types, written once into a file this plugin owns.

use super::run::Run;
use crate::emit::Buf;

/// Where the prelude is written, relative to the output directory.
pub(super) const PRELUDE_PATH: &str = "buffers/wellknown.thrift";

/// The package the substituted records live in: not `google.protobuf`, since
/// these are this plugin's renderings and not Google's schema.
const NAMESPACE: &str = "buffers.wellknown";

/// What an including file writes before a prelude type.
const PREFIX: &str = "wellknown";

/// One substituted record, in the order the prelude lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Prelude {
    /// Stands for `google.protobuf.Timestamp`.
    Timestamp,
    /// Stands for `google.protobuf.Duration`.
    Duration,
    /// Stands for `google.protobuf.Empty`.
    Empty,
    /// Stands for `google.protobuf.Any`.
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

/// The definition of Timestamp.
const TIMESTAMP: &str = "/**
 * Timestamp is google.protobuf.Timestamp: seconds since the Unix epoch plus a
 * nanosecond adjustment.
 */
struct Timestamp {
  1: i64 seconds
  2: i32 nanos
}";

/// The definition of Duration.
const DURATION: &str = "/**
 * Duration is google.protobuf.Duration: a signed span.
 */
struct Duration {
  1: i64 seconds
  2: i32 nanos
}";

/// The definition of Empty.
const EMPTY: &str = "/**
 * Empty is google.protobuf.Empty, for the case where it is a field's type. A
 * method returning it returns Thrift's own void instead, which needs no record.
 */
struct Empty {}";

/// The definition of Any.
const ANY: &str = "/**
 * Any is google.protobuf.Any: a type URL and an opaque payload. The payload stays
 * opaque \u{2014} resolving it needs a descriptor pool, which a Thrift reader does not
 * have.
 */
struct Any {
  1: string type_url
  2: binary value
}";

impl Run<'_> {
    /// Records that a rendering reached for a substituted record, so the prelude
    /// carries exactly what is used and the including file names it.
    pub(super) fn need_prelude(&mut self, p: Prelude) {
        self.needed.insert(p);
        self.file_needs.insert(p);
    }

    /// A reference to a prelude type from inside a file body.
    pub(super) fn prelude_ref(&self, name: &str) -> String {
        format!("{PREFIX}.{name}")
    }

    /// The shared file, or nothing when no file needed it.
    pub(super) fn prelude(&self) -> Option<String> {
        if self.needed.is_empty() {
            return None;
        }
        let mut b = Buf::new();
        b.raw(&self.banner(PRELUDE_PATH));
        b.line("");
        b.line(&format!("namespace * {NAMESPACE}"));
        b.line(&format!("namespace java com.{NAMESPACE}"));
        b.line(&format!("namespace go {PREFIX}"));
        for kind in &self.needed {
            b.line("");
            for line in kind.body().split('\n') {
                b.line(line);
            }
        }
        Some(String::from_utf8_lossy(&b.bytes()).into_owned())
    }
}
