//! The attribute declarations flatcc needs, added to a copy of a schema.
//!
//! The `.fbs` files this tool emits are written for flatc, which knows more
//! attributes than flatcc 0.6.4 does. Measured against flatcc 0.6.4, it accepts
//! `id`, `required`, `key`, `deprecated`, `original_order` and `bit_flags`
//! as they are written here, and refuses one: `shared` ("unknown attribute not
//! declared"). A schema may declare it with `attribute "shared";`; flatcc takes
//! that declaration unused, taking it again in an included file, and anywhere
//! after the includes (an `attribute` before an `include` is refused). So the
//! declaration goes on the line of the `namespace` statement, which every emitted
//! file has after its includes. No line moves, and flatcc's line numbers still
//! point into the user's file; only a column on that one line shifts.

/// The attributes the flatbuffers target can write that flatcc 0.6.4 lacks.
pub(crate) const UNDECLARED: [&str; 1] = ["shared"];

/// Returns the schema with the declarations it needs, or a copy of it when it
/// needs none or has no namespace line to put them on. Nothing else changes: the
/// bytes of every other line, and its line ends, are kept.
pub(crate) fn declare(body: &[u8]) -> Vec<u8> {
    let text = String::from_utf8_lossy(body);
    let used: Vec<&str> = UNDECLARED
        .iter()
        .copied()
        .filter(|a| text.lines().any(|l| uses(l, a)))
        .collect();
    let decl: String = used
        .iter()
        .map(|a| format!(" attribute \"{a}\";"))
        .collect();
    let mut out = Vec::with_capacity(body.len() + decl.len());
    let mut done = used.is_empty();
    for line in body.split_inclusive(|b| *b == b'\n') {
        if !done && is_namespace(line) {
            let end = line
                .iter()
                .rposition(|b| *b != b'\n' && *b != b'\r')
                .map_or(0, |i| i + 1);
            out.extend_from_slice(&line[..end]);
            out.extend_from_slice(decl.as_bytes());
            out.extend_from_slice(&line[end..]);
            done = true;
        } else {
            out.extend_from_slice(line);
        }
    }
    out
}

/// Whether a line is the `namespace` statement, a whole one on its line.
fn is_namespace(line: &[u8]) -> bool {
    let text = String::from_utf8_lossy(line);
    let t = text.trim_end();
    t.starts_with("namespace ") && t.ends_with(';')
}

/// Whether a line writes the attribute in a parenthesised list. A comment line
/// does not. A false hit only declares an attribute that is not used, which
/// flatcc accepts.
fn uses(line: &str, attr: &str) -> bool {
    if line.trim_start().starts_with("//") {
        return false;
    }
    let Some((_, list)) = line.split_once('(') else {
        return false;
    };
    let word = |c: char| c.is_alphanumeric() || c == '_';
    list.match_indices(attr).any(|(i, _)| {
        let before = list[..i].chars().next_back();
        let after = list[i + attr.len()..].chars().next();
        !before.is_some_and(word) && !after.is_some_and(word)
    })
}
