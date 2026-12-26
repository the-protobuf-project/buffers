//! What this target emits and where it goes: which declarations survive the
//! skip and target filters, and the path helpers every renderer shares.

use crate::graph::{self, Enum, File, Message, Schema, Service};

/// Whether a target allow-list admits Cap'n Proto. An empty list admits all.
pub(super) fn allows(list: &[String]) -> bool {
    graph::allows(list, "capnp")
}

/// The file's emittable top-level messages.
pub(super) fn top_level<'a>(schema: &'a Schema, f: &File) -> Vec<&'a Message> {
    let found = f.messages.iter().filter_map(|n| schema.message(n));
    found
        .filter(|m| !(m.skip || m.is_map_entry || !allows(&m.targets)))
        .collect()
}

/// The file's emittable top-level enums.
pub(super) fn top_level_enums<'a>(schema: &'a Schema, f: &File) -> Vec<&'a Enum> {
    let found = f.enums.iter().filter_map(|n| schema.enum_(n));
    found.filter(|e| !e.skip).collect()
}

/// The services this target renders an interface for.
pub(super) fn emittable_services(f: &File) -> Vec<&Service> {
    let keep = |s: &&Service| !(s.skip || !s.capnp_interface || !allows(&s.targets));
    f.services.iter().filter(keep).collect()
}

/// Go's `path.Ext`: the suffix from the last dot of the final element.
pub(super) fn ext(p: &str) -> &str {
    for (i, c) in p.char_indices().rev() {
        if c == '/' {
            break;
        }
        if c == '.' {
            return &p[i..];
        }
    }
    ""
}

/// Go's `path.Base`: the last element, `.` for an empty path, `/` for only slashes.
pub(super) fn base(p: &str) -> &str {
    if p.is_empty() {
        return ".";
    }
    let t = p.trim_end_matches('/');
    if t.is_empty() {
        return "/";
    }
    t.rsplit('/').next().unwrap_or(t)
}

/// Maps a proto path onto its `.capnp` sibling.
pub(super) fn capnp_path(proto_path: &str) -> String {
    let stem = proto_path
        .strip_suffix(ext(proto_path))
        .unwrap_or(proto_path);
    format!("{stem}.capnp")
}
