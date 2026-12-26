//! FlatBuffers: a type of an imported file is named with the namespace of that file.
//! The text below is what v0.2.4 wrote under protoc for the probe of
//! `flatbuffers_probe_input.rs`, below the file header.

mod model;
#[path = "flatbuffers_probe_input.rs"]
mod probe;

use buffers_core::graph::Options;
use buffers_core::provenance::Info;
use buffers_core::targets::{Request, Target};
use model::inline::build_of;

/// What v0.2.4 wrote for `a/v1/a.fbs`, below its header.
const V024: &str = r##"include "dep/v1/dep.fbs";

namespace a.v1;

/// Entry of Holder.by_name, which is a proto map.
/// FlatBuffers has no map type; a vector of tables with a (key) field is the
/// idiom, and it keeps the lookup rather than only the data.
table HolderByNameEntry {
  key:string (key);
  value:dep.ns.Thing;
}

/// Wrapper for the "second" arm of Holder.pick.
/// A FlatBuffers union may only hold tables, so a non-table arm is boxed.
table HolderPickSecond {
  value:dep.ns.Color;
}

/// Wrapper for the "third" arm of Holder.pick.
/// A FlatBuffers union may only hold tables, so a non-table arm is boxed.
table HolderPickThird {
  value:int;
}

/// Arms are ordered by proto field number: a FlatBuffers union's
/// discriminants are positional, so appending is safe and reordering is not.
union HolderPick { Thing, HolderPickSecond, HolderPickThird }

table Holder {
  thing:dep.ns.Thing (id: 0);
  color:dep.ns.Color (id: 1);
  things:[dep.ns.Thing] (id: 2);
  by_name:[HolderByNameEntry] (id: 3);
  part:dep.ns.Part (id: 4);
  mode:dep.ns.Mode (id: 5);
  pick:HolderPick (id: 7);
}
"##;

/// The text of a file below its header: the first line that is not a comment of
/// the header, after the header has begun.
fn below_header(text: &str) -> &str {
    let mut at = 0;
    let mut begun = false;
    for line in text.split_inclusive('\n') {
        if line.starts_with("//") {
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
    let answer = Target::Flatbuffers
        .render(&req)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(answer.files.len(), 1);
    assert_eq!(answer.files[0].path, "a/v1/a.fbs");
    let content = &answer.files[0].content;
    assert_eq!(below_header(content), V024);
}
