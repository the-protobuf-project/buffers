//! Cap'n Proto: a type of an imported file is named through the alias of that file.
//! The text below is what v0.2.4 wrote under protoc for the probe of
//! `flatbuffers_probe_input.rs`, below the file header.

mod model;
#[path = "flatbuffers_probe_input.rs"]
mod probe;

use buffers_core::graph::Options;
use buffers_core::provenance::Info;
use buffers_core::targets::{Request, Target};
use model::inline::build_of;

/// What v0.2.4 wrote for `a/v1/a.capnp`, below its header.
const V024: &str = r##"using Cxx = import "/capnp/c++.capnp";
$Cxx.namespace("a::v1");

using Dep = import "/dep/v1/dep.capnp";

struct Holder @0xc54dbfeefb714712 {
  thing @0 :Dep.Thing;
  color @1 :Dep.Color;
  things @2 :List(Dep.Thing);
  byName @3 :List(HolderByNameEntry);
  part @4 :Dep.Thing.Part;
  mode @5 :Dep.Thing.Mode;
  pick :union {
    first @6 :Dep.Thing;
    second @7 :Dep.Color;
    third @8 :Int32;
  }

  # Entry of byName, which is a proto map. Cap'n Proto has no map type and no
  # keyed-list convention, so a list of pairs is the whole of what it can say:
  # uniqueness and lookup are the reader's responsibility.
  struct HolderByNameEntry @0xa75d89f43a05073e {
    key @0 :Text;
    value @1 :Dep.Thing;
  }
}

interface Svc @0x9a41074d6b1b5a99 {
  # AIP-131 standard method.
  get @0 (request :Dep.Thing) -> (response :Holder);

  put @1 (request :Holder) -> (response :Dep.Thing);
}
"##;

/// The text of a file below its header: the first line that is not a comment of
/// the header, after the header has begun.
fn below_header(text: &str) -> &str {
    let mut at = 0;
    let mut begun = false;
    for line in text.split_inclusive('\n') {
        if line.starts_with("#") {
            begun = true;
        } else if begun {
            break;
        }
        at += line.len();
    }
    &text[at..]
}

#[test]
fn the_imported_types_read_what_v024_read_of_their_file() {
    let main = [("a/v1/a.proto", probe::MAIN)];
    let dep = [("dep/v1/dep.proto", probe::DEP)];
    let schema = build_of(&main, &dep, &Options::default()).unwrap_or_else(|e| panic!("{e}"));
    let info = Info::default();
    let req = Request {
        schema: &schema,
        info: &info,
        languages: &[],
        go_module: "",
        lang: "",
    };
    let answer = Target::Capnp.render(&req).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(answer.files.len(), 1);
    assert_eq!(answer.files[0].path, "a/v1/a.capnp");
    let content = &answer.files[0].content;
    assert_eq!(below_header(content), V024);
}
