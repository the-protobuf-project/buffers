//! The records Cap'n Proto does not have and proto assumes.
//!
//! `google.protobuf.Timestamp` and friends are declared in files this module
//! does not own, so they are substituted with records in a namespace this
//! plugin owns. Fewer are needed than for FlatBuffers: `Void` is exactly
//! `Empty`, and `List(Text)` is exactly a `FieldMask`.

use super::run::{Run, finish};
use crate::capnpid::{derive_file_id, derive_type_id};
use crate::diag::go_quote;
use crate::emit::Buf;
use crate::graph::File;

/// Where the prelude is written, relative to the output directory.
pub(super) const PRELUDE_PATH: &str = "buffers/wellknown.capnp";

/// The Go import stamped into the prelude's synthetic file. No such package is
/// published; capnpc-go only needs a stable string.
const PRELUDE_GO_IMPORT: &str = "buffers/wellknown";

/// The `using` name importing files bind the prelude to. It is fixed so that a
/// body can reference it before the header that declares it is assembled.
pub(super) const PRELUDE_ALIAS: &str = "Wellknown";

/// One substituted well-known record, in the order the prelude writes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Prelude {
    /// Substitutes `google.protobuf.Timestamp`.
    Timestamp,
    /// Substitutes `google.protobuf.Duration`.
    Duration,
    /// Substitutes `google.protobuf.Any`.
    Any,
}

/// A reference to a prelude type from inside a file body.
pub(super) fn prelude_ref(name: &str) -> String {
    format!("{PRELUDE_ALIAS}.{name}")
}

impl Prelude {
    /// The name its type id is derived from.
    fn id_name(self) -> &'static str {
        match self {
            Prelude::Timestamp => "buffers.wellknown.Timestamp",
            Prelude::Duration => "buffers.wellknown.Duration",
            Prelude::Any => "buffers.wellknown.Any",
        }
    }

    /// The record definition: field layouts match the proto definitions, so a
    /// payload converted between the two carries the same numbers.
    fn body(self) -> String {
        let id = derive_type_id(self.id_name());
        match self {
            Prelude::Timestamp => format!(
                "# Timestamp is google.protobuf.Timestamp: seconds since the Unix epoch plus a\n\
                 # nanosecond adjustment.\n\
                 struct Timestamp @0x{id:016x} {{\n  seconds @0 :Int64;\n  nanos @1 :Int32;\n}}"
            ),
            Prelude::Duration => format!(
                "# Duration is google.protobuf.Duration: a signed span.\n\
                 struct Duration @0x{id:016x} {{\n  seconds @0 :Int64;\n  nanos @1 :Int32;\n}}"
            ),
            Prelude::Any => format!(
                "# Any is google.protobuf.Any: a type URL and an opaque payload. The payload stays\n\
                 # opaque — resolving it needs a descriptor pool, which a Cap'n Proto reader does\n\
                 # not have.\n\
                 struct Any @0x{id:016x} {{\n  typeUrl @0 :Text;\n  value @1 :Data;\n}}"
            ),
        }
    }
}

impl Run<'_> {
    /// Renders the shared file, or None when nothing needed it.
    pub fn prelude(&mut self) -> Option<String> {
        if self.needed.is_empty() {
            return None;
        }
        let mut b = Buf::new();
        b.linef(format_args!("@0x{:016x};", derive_file_id(PRELUDE_PATH)));
        b.line("");
        b.raw(&self.banner(PRELUDE_PATH));
        b.line("");
        b.line("using Cxx = import \"/capnp/c++.capnp\";");
        let ns = go_quote("buffers::wellknown");
        b.linef(format_args!("$Cxx.namespace({ns});"));

        // The prelude needs the annotations every other file does: capnpc-go
        // rejects any file without a package annotation. It is synthetic, so the
        // values are this module's rather than read from a .proto.
        let synthetic = File {
            path: PRELUDE_PATH.to_string(),
            package: "buffers.wellknown".to_string(),
            go_package: "wellknown".to_string(),
            go_import: PRELUDE_GO_IMPORT.to_string(),
            jvm_package: "com.buffers.wellknown".to_string(),
            ..File::default()
        };
        self.annotation_header(&mut b, &synthetic);

        for p in &self.needed {
            b.line("");
            for line in p.body().split('\n') {
                b.line(line);
            }
        }
        Some(finish(&b))
    }
}
