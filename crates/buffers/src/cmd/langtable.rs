//! The languages each target lists: what its compiler can produce from the
//! emitted schema, in the order the Go targets declare them.

/// Languages flatc can compile the emitted schema into.
const FLATBUFFERS: &[&str] = &[
    "cpp",
    "csharp",
    "dart",
    "go",
    "java",
    "kotlin",
    "kotlin-kmp",
    "lobster",
    "lua",
    "nim",
    "php",
    "python",
    "rust",
    "swift",
    "ts",
];

/// Languages `capnp compile` can produce; only c++ ships with Cap'n Proto.
const CAPNP: &[&str] = &[
    "c++", "cpp", "go", "rust", "java", "kotlin", "python", "ts", "csharp",
];

/// The union of what `thrift --gen` produces across releases.
const THRIFT: &[&str] = &[
    "c_glib", "cl", "cpp", "d", "dart", "delphi", "erl", "go", "gv", "haxe", "html", "java",
    "javame", "js", "json", "kotlin", "lua", "markdown", "mmd", "netstd", "ocaml", "perl", "php",
    "py", "rb", "rs", "st", "swift", "xml", "xsd",
];

/// What rosidl produces.
const ROS: &[&str] = &["c", "cpp", "python"];

/// What the Wire target renders build configuration for.
const WIRE: &[&str] = &["kotlin", "java", "swift"];

/// What nanopb_generator produces.
const NANOPB: &[&str] = &["c"];

/// What erpcgen produces.
const ERPC: &[&str] = &["c", "python", "java"];

/// The targets of the table of `buffers targets`, in its order. nanopb and erpc are not
/// among them: `buffers targets` gives each a line of its own below the table.
pub const TARGETS: [&str; 5] = ["flatbuffers", "capnp", "thrift", "ros", "wire"];

/// The languages a target lists, without the schema-only entry every target has.
pub fn languages(target: &str) -> &'static [&'static str] {
    match target {
        "flatbuffers" => FLATBUFFERS,
        "capnp" => CAPNP,
        "thrift" => THRIFT,
        "ros" => ROS,
        "wire" => WIRE,
        "nanopb" => NANOPB,
        "erpc" => ERPC,
        _ => &[],
    }
}

/// Whether this build has a target of this name.
pub fn known(target: &str) -> bool {
    !languages(target).is_empty()
}

/// The target names as an error message lists them: sorted, comma separated.
pub fn valid_targets() -> String {
    let mut names = TARGETS.to_vec();
    names.extend(["nanopb", "erpc"]);
    names.sort_unstable();
    names.join(", ")
}
