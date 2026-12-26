//! What flatcc 0.6.4 still refuses, said as the construct and not as flatcc's
//! text alone.
//!
//! There is no workaround for any of these: the schema is the one flatc takes,
//! and it stays as emitted. The user sees which file, which construct and that
//! flatcc is the one that refuses, with flatcc's own line kept.
//!
//! | flatcc says (after `error: `)                      | the construct                          |
//! |----------------------------------------------------|----------------------------------------|
//! | `enum type requires an explicit initializer ...`    | an enum with no zero value             |
//! | `symbol already defined`                           | two types of one name                  |
//! | `'.': Declaration expected`                        | a dotted type name                     |
//! | `vector type can only be one-dimensional`          | a vector of vectors                    |
//! | `unknown type reference`                           | a type that no schema declares         |
//!
//! A message that is not in the table is not explained: the run ends as every
//! other compiler's does, with flatcc's text and the exit status.

/// The table: a part of flatcc's message, and the construct it stands for.
pub(crate) const LIMITS: [(&str, &str); 5] = [
    (
        "enum type requires an explicit initializer because it has no 0 value",
        "an enum with no zero value",
    ),
    ("symbol already defined", "two types of one name"),
    ("'.': Declaration expected", "a dotted type name"),
    (
        "vector type can only be one-dimensional",
        "a vector of vectors",
    ),
    (
        "unknown type reference",
        "a reference to a type that no schema declares",
    ),
];

/// Finds the schema file a base name in flatcc's message stands for: the one file
/// of that name in the schema tree, or else the one of the files being compiled.
/// When that stays ambiguous, the name is given with the directory to look in.
fn locate(name: &str, schema_dir: &str, schemas: &[String], given: &[String]) -> String {
    if name.starts_with('/') {
        return name.to_string();
    }
    let dir = schema_dir.trim_end_matches('/');
    let base = |p: &&String| p.rsplit('/').next() == Some(name);
    let all: Vec<&String> = schemas.iter().filter(base).collect();
    let mine: Vec<&String> = given.iter().filter(base).collect();
    match (all.as_slice(), mine.as_slice()) {
        ([one], _) | (_, [one]) => format!("{dir}/{one}"),
        _ => format!("{name} (one of the files in {dir})"),
    }
}

/// Explains the first error of flatcc's text, or returns None when it is not one
/// of the known limits. `text` has the user's paths in it already; a relative
/// file name is taken to be below `schema_dir`.
pub(crate) fn explain(
    text: &str,
    schema_dir: &str,
    schemas: &[String],
    given: &[String],
) -> Option<String> {
    let line = text.lines().find(|l| l.contains(": error: "))?;
    let (head, message) = line.split_once(": error: ")?;
    let (_, construct) = LIMITS.iter().find(|(p, _)| message.contains(p))?;
    let mut parts = head.rsplitn(3, ':');
    let (_col, _line, file) = (parts.next()?, parts.next()?, parts.next()?);
    let at = file.len();
    let file = locate(file, schema_dir, schemas, given);
    // flatcc names a file by its base name only, so the line is put right too.
    let said = if head.starts_with('/') || file.ends_with(')') {
        line.to_string()
    } else {
        format!("{file}{}", &line[at..])
    };
    Some(format!(
        "flatcc cannot compile {file}: it has {construct}, which flatcc does not support \
and buffers does not work around; flatcc says: {said}"
    ))
}
