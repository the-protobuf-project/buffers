//! The mapping from a field and its bounds to nanopb options.
//!
//! `max_len` and `fixed_len` are one number each. On a string or bytes field the
//! number is a size in bytes; on a repeated field or a map it counts elements, as
//! it does for ROS, and then nothing says how large one string of the list is.
//! nanopb 0.4.9.3 reads the options below as follows, each checked by a test that
//! compiles and runs its output:
//!
//! - `max_length:N` on a string: `char f[N + 1]`, the NUL byte added by nanopb.
//!   (`max_size` would count the NUL byte, so it is not used for strings.)
//! - `max_size:N` on bytes: a size and N bytes. With `fixed_length:true`, exactly
//!   N bytes and no size.
//! - `max_count:N` on a list: a count and N elements. With `fixed_count:true`,
//!   exactly N elements and no count; decoding any other number fails.

use super::Run;
use super::files::types_of;
use super::problem::Problem;
use crate::graph::{Field, Kind, Message};

/// What nanopb is told about one field, and what stays wrong with it.
#[derive(Debug, Default)]
pub(super) struct Shape {
    /// The options, as the `.options` file writes them; empty when none is needed.
    pub options: String,
    /// Why the field is not a plain member of the C struct, if it is not.
    pub problem: Option<Problem>,
}

impl Shape {
    /// A field that is left out of the C struct.
    fn ignored(problem: Option<Problem>) -> Shape {
        Shape {
            options: "type:FT_IGNORE".into(),
            problem,
        }
    }
}

/// Whether the kind has a size of its own that a schema has to bound.
fn sized(k: Kind) -> bool {
    matches!(k, Kind::String | Kind::Bytes)
}

/// The option that bounds the number of elements, or none without a bound.
fn count(f: &Field) -> Option<String> {
    match (f.fixed_len, f.max_len) {
        (0, 0) => None,
        (0, max) => Some(format!("max_count:{max}")),
        (fixed, _) => Some(format!("max_count:{fixed} fixed_count:true")),
    }
}

/// A single string or bytes field.
fn single(f: &Field) -> Shape {
    let size = if f.fixed_len > 0 {
        f.fixed_len
    } else {
        f.max_len
    };
    let options = match (size, f.kind) {
        (0, _) => String::new(),
        (n, Kind::String) => format!("max_length:{n}"),
        (n, _) if f.fixed_len > 0 => format!("max_size:{n} fixed_length:true"),
        (n, _) => format!("max_size:{n}"),
    };
    Shape {
        options,
        problem: (size == 0).then_some(Problem::NoSize(f.kind)),
    }
}

/// A repeated field or a map.
fn list(f: &Field) -> Shape {
    let options = count(f);
    let bounded = options.is_some();
    let halves = [f.map_key.as_deref(), f.map_value.as_deref()];
    let loose = halves.into_iter().flatten().find(|h| sized(h.kind));
    let problem = match (f.kind, bounded) {
        (Kind::Map, true) => loose.map(|h| Problem::LooseEntry(h.kind)),
        (Kind::Map, false) => Some(Problem::NoCount("map")),
        (k, true) if sized(k) => Some(Problem::NoElementSize(k)),
        (k, false) if sized(k) => Some(Problem::NoCountOrSize(k)),
        (_, true) => None,
        (_, false) => Some(Problem::NoCount("repeated field")),
    };
    Shape {
        options: options.unwrap_or_default(),
        problem,
    }
}

impl Run<'_> {
    /// What nanopb is told about the field `f` of the message `m`.
    pub(super) fn shape(&self, m: &Message, f: &Field) -> Shape {
        if self.left_out(m, f) {
            return Shape::ignored(None);
        }
        if f.group {
            return Shape::ignored(Some(Problem::Group));
        }
        if let Some(gone) = types_of(f).find(|n| self.type_hidden(n)) {
            return Shape::ignored(Some(Problem::HiddenType(gone.into())));
        }
        if self.cut.contains(&f.node) {
            return Shape {
                options: "type:FT_CALLBACK".into(),
                problem: Some(Problem::Cycle),
            };
        }
        if f.repeated || f.kind == Kind::Map {
            list(f)
        } else if sized(f.kind) {
            single(f)
        } else {
            Shape::default()
        }
    }
}
