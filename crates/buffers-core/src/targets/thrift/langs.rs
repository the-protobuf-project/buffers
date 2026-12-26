//! The generators `thrift --gen` can produce from the emitted IDL.

/// The language every target supports: emit the IDL and compile nothing.
pub const SCHEMA_ONLY: &str = "schema";

/// What `thrift --gen` can produce, as a superset across versions, led by the
/// schema-only entry. The spellings are the compiler's own.
const LANGUAGES: [&str; 31] = [
    SCHEMA_ONLY,
    "c_glib",
    "cl",
    "cpp",
    "d",
    "dart",
    "delphi",
    "erl",
    "go",
    "gv",
    "haxe",
    "html",
    "java",
    "javame",
    "js",
    "json",
    "kotlin",
    "lua",
    "markdown",
    "mmd",
    "netstd",
    "ocaml",
    "perl",
    "php",
    "py",
    "rb",
    "rs",
    "st",
    "swift",
    "xml",
    "xsd",
];

/// Spellings the other targets use, mapped onto the generator names thrift knows.
const ALIASES: [(&str, &str); 9] = [
    ("c++", "cpp"),
    ("c#", "netstd"),
    ("csharp", "netstd"),
    ("erlang", "erl"),
    ("javascript", "js"),
    ("python", "py"),
    ("ruby", "rb"),
    ("rust", "rs"),
    ("smalltalk", "st"),
];

/// The languages the target offers, the schema-only entry first.
pub fn languages() -> &'static [&'static str] {
    &LANGUAGES
}

/// Resolves a language alias to the generator name thrift knows.
pub fn normalize_lang(lang: &str) -> String {
    ALIASES
        .iter()
        .find(|(from, _)| *from == lang)
        .map_or(lang, |(_, to)| to)
        .to_string()
}

/// Whether the target can emit the language, after resolving its alias.
pub fn supports(lang: &str) -> bool {
    let want = normalize_lang(lang);
    LANGUAGES.contains(&want.as_str())
}
