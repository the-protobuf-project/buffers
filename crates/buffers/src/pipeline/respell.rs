//! Gives the files of a request the names the config spelled.
//!
//! The old compiler kept a file under the name it was asked for: with
//! `generate: ["./a/b.proto"]` the file is `./a/b.proto` in the header, in the
//! Cap'n Proto id and in the output path, while kiln names it `a/b.proto`. The
//! request is rewritten to say the first: the names of the descriptors and of
//! their imports, and every JSON string of kiln's graph and facts that is
//! exactly such a name. The parts of the Context that point into that JSON
//! move with it. Files that only the stub of [`super::builtin`] brought are
//! dropped.

use super::request::{fields, put_bytes};
use kiln_abi::pluginv1::{Attachment, Context, KILN_CONTEXT_FIELD, Range};
use kiln_abi::prost::Message;

/// The field of `CodeGeneratorRequest` that holds the descriptors of the files.
const PROTO_FILE: u64 = 15;
/// The field that holds the same descriptors with the options kept in source.
const SOURCE_FILE: u64 = 17;
/// The field of `FileDescriptorProto` that holds the name.
const NAME: u64 = 1;
/// The field of `FileDescriptorProto` that lists the imports.
const DEPENDENCY: u64 = 3;

/// What is to change in a request.
#[derive(Debug, Clone, Copy)]
pub struct Changes<'a> {
    /// Pairs of the name kiln gave a file and the name the config spelled.
    pub rename: &'a [(String, String)],
    /// Files to leave out of the request.
    pub drop: &'a [String],
}

impl Changes<'_> {
    /// The spelling of `name`, when it has one.
    fn spelled(&self, name: &[u8]) -> Option<&str> {
        let name = std::str::from_utf8(name).ok()?;
        let hit = self.rename.iter().find(|(from, _)| from == name)?;
        Some(hit.1.as_str())
    }
}

/// One string of JSON that is replaced.
struct Edit {
    at: usize,
    old: usize,
    new: Vec<u8>,
}

/// `s` as a JSON string with its quotes.
fn json(s: &str) -> Vec<u8> {
    let mut out = vec![b'"'];
    for c in s.chars() {
        match c {
            '"' => out.extend_from_slice(b"\\\""),
            '\\' => out.extend_from_slice(b"\\\\"),
            c if u32::from(c) < 0x20 => {
                out.extend_from_slice(format!("\\u{:04x}", u32::from(c)).as_bytes())
            }
            c => out.extend_from_slice(c.to_string().as_bytes()),
        }
    }
    out.push(b'"');
    out
}

/// Reports whether the quote at `at` is escaped, so that it is no start of a string.
fn escaped(data: &[u8], at: usize) -> bool {
    data[..at].iter().rev().take_while(|&&b| b == b'\\').count() % 2 == 1
}

/// Replaces every JSON string that is a name to rename, and says what it did.
fn replace(data: &[u8], c: &Changes<'_>) -> (Vec<u8>, Vec<Edit>) {
    let mut edits: Vec<Edit> = Vec::new();
    for (from, to) in c.rename {
        let (token, new) = (json(from), json(to));
        let mut i = 0;
        while let Some(p) = data[i..].windows(token.len()).position(|w| w == token) {
            let at = i + p;
            if !escaped(data, at) {
                edits.push(Edit {
                    at,
                    old: token.len(),
                    new: new.clone(),
                });
            }
            i = at + token.len();
        }
    }
    edits.sort_by_key(|e| e.at);
    let (mut out, mut pos, mut kept) = (Vec::with_capacity(data.len()), 0, Vec::new());
    for e in edits {
        if e.at < pos {
            continue;
        }
        out.extend_from_slice(&data[pos..e.at]);
        out.extend_from_slice(&e.new);
        pos = e.at + e.old;
        kept.push(e);
    }
    out.extend_from_slice(&data[pos..]);
    (out, kept)
}

/// Where the byte at `pos` of the old text is in the new one.
fn moved(pos: u64, edits: &[Edit]) -> u64 {
    let Ok(pos) = usize::try_from(pos) else {
        return pos;
    };
    let before = edits.iter().filter(|e| e.at + e.old <= pos);
    let (grown, shrunk) = before.fold((0, 0), |(g, s), e| (g + e.new.len(), s + e.old));
    u64::try_from(pos + grown - shrunk).unwrap_or(u64::MAX)
}

/// The same run of bytes after the edits.
fn remap(r: Range, edits: &[Edit]) -> Range {
    let (start, end) = (
        moved(r.offset, edits),
        moved(r.offset.saturating_add(r.length), edits),
    );
    Range {
        offset: start,
        length: end - start,
    }
}

/// The encoded Context field with the names changed.
fn context(payload: &[u8], c: &Changes<'_>) -> Result<Vec<u8>, String> {
    let mut ctx = Context::decode(payload).map_err(|e| e.to_string())?;
    let ((ir, ir_edits), (facts, facts_edits)) = (replace(&ctx.ir, c), replace(&ctx.facts, c));
    for f in &mut ctx.files {
        if let Some(to) = c.spelled(f.path.as_bytes()) {
            f.path = to.to_string();
        }
        f.ir = f.ir.map(|r| remap(r, &ir_edits));
        f.facts = f.facts.iter().map(|&r| remap(r, &facts_edits)).collect();
    }
    (ctx.ir, ctx.facts) = (ir, facts);
    Ok(Attachment {
        kiln_context: Some(ctx),
    }
    .encode_to_vec())
}

/// A descriptor with its name and its imports spelled.
fn file(payload: &[u8], c: &Changes<'_>) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(payload.len());
    for f in fields(payload)? {
        match c
            .spelled(f.payload)
            .filter(|_| f.number == NAME || f.number == DEPENDENCY)
        {
            Some(to) => put_bytes(&mut out, f.number, to.as_bytes()),
            None => out.extend_from_slice(f.raw),
        }
    }
    Ok(out)
}

/// Returns the encoded request with the changes made; every field it does
/// not mention is copied as it is encoded.
pub fn apply(raw: &[u8], c: &Changes<'_>) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(raw.len());
    for f in fields(raw)? {
        if f.number == PROTO_FILE || f.number == SOURCE_FILE {
            let name = fields(f.payload)?.into_iter().find(|n| n.number == NAME);
            let name = name.map_or(String::new(), |n| {
                String::from_utf8_lossy(n.payload).into_owned()
            });
            if !c.drop.contains(&name) {
                put_bytes(&mut out, f.number, &file(f.payload, c)?);
            }
        } else if f.number == u64::from(KILN_CONTEXT_FIELD) {
            out.extend_from_slice(&context(f.payload, c)?);
        } else {
            out.extend_from_slice(f.raw);
        }
    }
    Ok(out)
}
