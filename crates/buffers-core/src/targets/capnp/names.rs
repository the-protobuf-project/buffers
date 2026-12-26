//! Cap'n Proto's identifier rules, which are stricter than proto's and not a
//! matter of style: a type name begins with an uppercase letter and a field,
//! enumerant or method name with a lowercase one. `display_name @1 :Text;` does
//! not compile, so every proto name goes through here.

use crate::naming::{camel, pascal, screaming_snake};

/// The words capnp's grammar claims, and the builtin type names: a struct named
/// `List` would shadow the list type and fail nowhere near the declaration.
const KEYWORDS: [&str; 33] = [
    "struct",
    "enum",
    "interface",
    "union",
    "group",
    "const",
    "annotation",
    "using",
    "import",
    "extends",
    "in",
    "of",
    "on",
    "as",
    "with",
    "from",
    "fixed",
    "Void",
    "Bool",
    "Int8",
    "Int16",
    "Int32",
    "Int64",
    "UInt8",
    "UInt16",
    "UInt32",
    "UInt64",
    "Float32",
    "Float64",
    "Text",
    "Data",
    "List",
    "AnyPointer",
];

/// Whether capnp's grammar claims the word.
fn is_keyword(s: &str) -> bool {
    KEYWORDS.contains(&s)
}

/// Suffixes a keyword with an underscore, the least surprising disambiguation.
fn guard(out: String) -> String {
    if is_keyword(&out) { out + "_" } else { out }
}

/// Renders a proto snake_case name as a member name: camelCase with a lowercase
/// initial. An empty result is `field`.
pub fn member(proto_name: &str) -> String {
    let out = camel(proto_name);
    if out.is_empty() {
        return "field".to_string();
    }
    guard(out)
}

/// Renders a proto type name as a type name: PascalCase with an uppercase
/// initial. An empty result is `Type`.
pub fn type_name(proto_name: &str) -> String {
    let out = pascal(proto_name);
    if out.is_empty() {
        return "Type".to_string();
    }
    guard(out)
}

/// Renders a proto enum value as an enumerant. The enum's name, as a prefix of
/// the value, is stripped when something legal remains: an enumerant may not
/// begin with a digit.
pub fn enumerant(enum_name: &str, value_name: &str) -> String {
    let prefix = format!("{}_", screaming_snake(enum_name));
    let mut trimmed = value_name;
    if let Some(rest) = value_name.strip_prefix(&prefix)
        && !rest.is_empty()
        && !starts_with_digit(rest)
    {
        trimmed = rest;
    }
    let out = camel(&trimmed.to_lowercase());
    if out.is_empty() {
        return "value".to_string();
    }
    guard(out)
}

/// Whether a name would begin with a digit, which is not a legal identifier.
fn starts_with_digit(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_digit)
}

/// Renders a dotted proto package as a C++ namespace, for `$Cxx.namespace`.
pub fn cxx_namespace(pkg: &str) -> String {
    pkg.replace('.', "::")
}
