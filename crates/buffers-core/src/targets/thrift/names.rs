//! Thrift's identifier rules: the words the compiler claims, and the flat scope
//! that folds a nested type's path into its name.

use crate::naming::pascal;

/// The words Thrift claims: its own keywords, its builtin type names, the
/// compiler's magic constants and the host-language words it reserves. They are
/// matched case-sensitively, as the compiler does.
const RESERVED: &[&str] = &[
    "namespace",
    "include",
    "cpp_include",
    "typedef",
    "struct",
    "union",
    "exception",
    "extends",
    "throws",
    "service",
    "enum",
    "const",
    "required",
    "optional",
    "oneway",
    "senum",
    "slist",
    "void",
    "bool",
    "byte",
    "i8",
    "i16",
    "i32",
    "i64",
    "double",
    "string",
    "binary",
    "map",
    "list",
    "set",
    "BEGIN",
    "END",
    "__CLASS__",
    "__DIR__",
    "__FILE__",
    "__FUNCTION__",
    "__LINE__",
    "__METHOD__",
    "__NAMESPACE__",
    "abstract",
    "alias",
    "and",
    "args",
    "as",
    "assert",
    "begin",
    "break",
    "case",
    "catch",
    "class",
    "clone",
    "continue",
    "declare",
    "def",
    "default",
    "del",
    "delete",
    "do",
    "dynamic",
    "elif",
    "else",
    "elseif",
    "elsif",
    "end",
    "enddeclare",
    "endfor",
    "endforeach",
    "endif",
    "endswitch",
    "endwhile",
    "ensure",
    "except",
    "exec",
    "false",
    "finally",
    "float",
    "for",
    "foreach",
    "from",
    "function",
    "global",
    "goto",
    "if",
    "implements",
    "import",
    "in",
    "inline",
    "instanceof",
    "interface",
    "is",
    "lambda",
    "module",
    "native",
    "new",
    "next",
    "nil",
    "not",
    "or",
    "package",
    "pass",
    "print",
    "private",
    "protected",
    "public",
    "raise",
    "redo",
    "register",
    "rescue",
    "retry",
    "return",
    "self",
    "sizeof",
    "static",
    "super",
    "switch",
    "synchronized",
    "then",
    "this",
    "throw",
    "transient",
    "true",
    "try",
    "undef",
    "unless",
    "unsigned",
    "until",
    "use",
    "var",
    "virtual",
    "volatile",
    "when",
    "while",
    "with",
    "xor",
    "yield",
];

/// Whether Thrift claims the word.
fn is_reserved(word: &str) -> bool {
    RESERVED.contains(&word)
}

/// Passes a proto name through unchanged unless Thrift claims it, in which case
/// it takes a trailing underscore. An empty name is `field`.
pub fn ident(proto_name: &str) -> String {
    if proto_name.is_empty() {
        return "field".to_string();
    }
    guard(proto_name.to_string())
}

/// The Thrift type name of a message, enum or service: its path below the
/// package folded into one name. An empty result is `Type`.
pub fn type_name(full_name: &str, pkg: &str) -> String {
    let out = flatten(full_name, pkg);
    if out.is_empty() {
        return "Type".to_string();
    }
    guard(out)
}

/// The type name of the union a oneof becomes: the owner's flattened name and
/// the oneof's name in Pascal case.
pub fn union_name(owner: &str, oneof_name: &str) -> String {
    guard(format!("{owner}{}", pascal(oneof_name)))
}

/// Adds the trailing underscore to a name Thrift claims.
fn guard(name: String) -> String {
    if is_reserved(&name) {
        return name + "_";
    }
    name
}

/// Joins a nested type's path into one name, since Thrift has a single flat
/// scope per file.
fn flatten(full_name: &str, pkg: &str) -> String {
    let prefix = format!("{pkg}.");
    let rest = full_name.strip_prefix(prefix.as_str()).unwrap_or(full_name);
    rest.split('.').map(pascal).collect()
}

/// The last dotted segment of a full proto name.
pub fn short_name(full_name: &str) -> &str {
    full_name
        .rsplit_once('.')
        .map_or(full_name, |(_, last)| last)
}
