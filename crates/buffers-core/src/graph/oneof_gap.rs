//! Gaps in kiln 0.4.4: its IR carries neither the options nor the comment of a
//! oneof, and not the comment of a file (the one before its `syntax`
//! statement). This is the one place the graph reads the request's descriptors.
//! It goes away when kiln's IR carries them.
//!
//! What is read: `(buffers.v1.oneof)` (extension 53005 of `OneofOptions`), from
//! the bytes of the request as they came, since the decoded descriptors lose
//! custom options; and, from the source info of a file to generate, the leading
//! comment of each oneof and the leading comment of the file (path 12).

use super::helpers::doc_of;
use super::wire::{fields, payloads, text};
use kiln_abi::plugin::Gen;
use std::collections::HashMap;

/// The extension number of `(buffers.v1.oneof)`.
const ONEOF_OPTION: u32 = 53005;
/// `CodeGeneratorRequest.proto_file`.
const REQUEST_FILE: u32 = 15;
/// `CodeGeneratorRequest.source_file_descriptors`.
const REQUEST_SOURCE_FILE: u32 = 17;

/// The path of the `syntax` statement in the source info, where protoc files
/// the comment block at the top of a file.
const FILE_COMMENT: i32 = 12;

/// What the descriptors say of one oneof.
struct Entry {
    /// The bytes of the `(buffers.v1.oneof)` message, when the oneof sets it.
    option: Option<Vec<u8>>,
    /// The leading comment as protoc wrote it.
    comment: String,
}

/// The options and comments of the oneofs of a request, by full name.
#[derive(Default)]
pub(super) struct OneofGap {
    /// Every oneof of the request.
    entries: HashMap<String, Entry>,
    /// The leading comment of each file to generate, by path, as protoc wrote it.
    files: HashMap<String, String>,
}

/// The comments of a file by path in its source info.
type Comments = HashMap<Vec<i32>, String>;

/// The leading comments of a file to generate, by path.
fn comments_of(g: &Gen, name: &str) -> Comments {
    let wanted = g.request().file_to_generate.iter().any(|f| f == name);
    let info = g.file(name).and_then(|f| f.source_code_info.as_ref());
    let locations = info
        .filter(|_| wanted)
        .map(|i| i.location.as_slice())
        .unwrap_or_default();
    locations
        .iter()
        .filter_map(|l| {
            Some((
                l.path.clone(),
                l.leading_comments.clone().filter(|c| !c.is_empty())?,
            ))
        })
        .collect()
}

/// The path of the child with the index, under the path of its parent.
fn child(path: &[i32], field: i32, index: usize) -> Vec<i32> {
    let mut at = path.to_vec();
    at.extend([field, i32::try_from(index).unwrap_or(i32::MAX)]);
    at
}

impl OneofGap {
    /// Reads the oneofs of every file of the request. A file of
    /// `source_file_descriptors` stands in for the one of the same name.
    pub(super) fn read(g: &Gen) -> Result<OneofGap, String> {
        let top = fields(g.raw())?;
        let mut files: Vec<(String, &[u8])> = Vec::new();
        for p in payloads(&top, REQUEST_FILE) {
            files.push((text(&fields(p)?, 1), p));
        }
        for p in payloads(&top, REQUEST_SOURCE_FILE) {
            let name = text(&fields(p)?, 1);
            if let Some(slot) = files.iter_mut().find(|(n, _)| *n == name) {
                slot.1 = p;
            }
        }
        let mut gap = OneofGap::default();
        for (name, bytes) in files {
            let comments = comments_of(g, &name);
            if let Some(c) = comments.get(&[FILE_COMMENT][..]) {
                gap.files.insert(name.clone(), c.clone());
            }
            let fs = fields(bytes)?;
            let package = text(&fs, 2);
            let scope = if package.is_empty() {
                String::new()
            } else {
                format!("{package}.")
            };
            for (i, m) in payloads(&fs, 4).enumerate() {
                gap.message(m, &scope, &child(&[], 4, i), &comments)?;
            }
        }
        Ok(gap)
    }

    /// Records the oneofs of one message and of those inside it. `path` is the
    /// message's path in the source info of its file.
    fn message(
        &mut self,
        b: &[u8],
        scope: &str,
        path: &[i32],
        comments: &Comments,
    ) -> Result<(), String> {
        let fs = fields(b)?;
        let full = format!("{scope}{}", text(&fs, 1));
        for (k, p) in payloads(&fs, 8).enumerate() {
            let od = fields(p)?;
            let mut option = None;
            for opts in payloads(&od, 2) {
                for v in payloads(&fields(opts)?, ONEOF_OPTION) {
                    option.get_or_insert_with(Vec::new).extend_from_slice(v);
                }
            }
            let comment = comments
                .get(&child(path, 8, k))
                .cloned()
                .unwrap_or_default();
            self.entries.insert(
                format!("{full}.{}", text(&od, 1)),
                Entry { option, comment },
            );
        }
        for (j, p) in payloads(&fs, 3).enumerate() {
            self.message(p, &format!("{full}."), &child(path, 3, j), comments)?;
        }
        Ok(())
    }

    /// The bytes of the `(buffers.v1.oneof)` option of the oneof, if it sets one.
    pub(super) fn option(&self, node: &str) -> Option<&[u8]> {
        self.entries.get(node)?.option.as_deref()
    }

    /// The leading comment of the file, as prose; empty for a file that is not
    /// generated.
    pub(super) fn file_doc(&self, path: &str) -> String {
        self.files.get(path).map(|c| doc_of(c)).unwrap_or_default()
    }

    /// The leading comment of the oneof, as prose.
    pub(super) fn doc(&self, node: &str) -> String {
        self.entries
            .get(node)
            .map(|e| doc_of(&e.comment))
            .unwrap_or_default()
    }
}
