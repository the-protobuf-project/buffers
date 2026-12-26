//! Thrift: a type of an imported file is named through the base name of that file.
//! The text below is what v0.2.4 wrote under protoc for the probe of
//! `flatbuffers_probe_input.rs`, below the file header.

mod model;
#[path = "flatbuffers_probe_input.rs"]
mod probe;

use buffers_core::graph::Options;
use buffers_core::provenance::Info;
use buffers_core::targets::{Request, Target};
use model::inline::build_of;

/// What v0.2.4 wrote for `a/v1/a.thrift`, below its header.
const V024: &str = r##"namespace * a.v1
namespace java a.v1

include "dep/v1/dep.thrift"

/**
 * The arms of Holder.pick. Exactly one member is set; the ids are the proto
 * field numbers the arms already had.
 */
union HolderPick {
  7: dep.Thing first
  8: dep.Color second
  9: i32 third
}

struct Holder {
  1: optional dep.Thing thing
  2: dep.Color color
  3: list<dep.Thing> things
  4: map<string, dep.Thing> by_name
  5: optional dep.ThingPart part
  6: dep.ThingMode mode
  /**
   * A proto oneof. The arms live in HolderPick, because Thrift declares a
   * union at file scope rather than inside the struct.
   */
  7: optional HolderPick pick
}

service Svc {
  /**
   * AIP-131 standard method.
   */
  Holder Get(1: dep.Thing request)

  dep.Thing Put(1: Holder request)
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
    let answer = Target::Thrift
        .render(&req)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(answer.files.len(), 1);
    assert_eq!(answer.files[0].path, "a/v1/a.thrift");
    let content = &answer.files[0].content;
    assert_eq!(below_header(content), V024);
    // v0.2.4 warned on stderr: includes "dep/v1/dep.thrift", which this run does
    // not generate.
    let warned: Vec<&str> = answer.diags.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(
        warned,
        ["includes \"dep/v1/dep.thrift\", which this run does not generate"]
    );
}
