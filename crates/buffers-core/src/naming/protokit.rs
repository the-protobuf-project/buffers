//! The protokit naming helpers that the buffers code calls, backed by kiln-abi.

use std::collections::HashSet;

/// Converts snake_case to PascalCase with Go acronyms: `author_id` becomes
/// `AuthorID`. Same as protokit `naming.PascalGo`.
pub fn pascal_go(s: &str) -> String {
    kiln_abi::naming::go_name(s)
}

/// Converts PascalCase to snake_case and keeps runs of capitals together:
/// `HTTPServer` becomes `http_server`. Same as protokit `naming.SnakeCase`.
pub fn snake_case(s: &str) -> String {
    kiln_abi::naming::snake(s)
}

/// Turns a type name into a lowercase Go file name, adding `guard` when the last
/// word would be read as a build constraint, and numbering a name already in
/// `used`. Same as protokit `naming.GoFileName`.
pub fn go_file_name(name: &str, guard: &str, used: &mut HashSet<String>) -> String {
    kiln_abi::naming::go_file(name, guard, used)
}

/// Returns `base`, or `base` with the smallest number from 2 up that is not in
/// `used`, and records the result. Same as protokit `naming.Unique`.
pub fn unique(base: &str, used: &mut HashSet<String>) -> String {
    kiln_abi::naming::unique(base, used)
}
