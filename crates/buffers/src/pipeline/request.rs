//! Rewrites kiln's plugin request into the one the Go tool's compiler produced.
//!
//! kiln asks for every input and lists the files in its own order. The Go tool
//! generated from exactly the files the config named and gave the files in the
//! order of a walk of their imports, dependencies first, so the request is
//! rewritten to say the same. Every field is copied as it is encoded, the
//! Context kiln attached after the request among them, so nothing is lost.

use kiln_abi::google::protobuf::FileDescriptorProto;
use kiln_abi::prost::Message;
use std::collections::{HashMap, HashSet};

/// The field of `CodeGeneratorRequest` that lists the files to generate.
const FILE_TO_GENERATE: u64 = 1;
/// The field that holds the descriptors of every file.
pub(super) const PROTO_FILE: u64 = 15;

/// How the files come in the rewritten request.
#[derive(Debug, Clone, Copy)]
pub enum Order<'a> {
    /// A walk of the imports of the files to generate: each file after the
    /// ones it imports, in the order it imports them.
    Imports,
    /// As given, such as the order of a descriptor set.
    Given(&'a [String]),
}

/// One top-level field of an encoded message: its number, its whole bytes and
/// the bytes of its value when it is length-delimited.
pub(super) struct Field<'a> {
    /// The field number.
    pub(super) number: u64,
    /// The bytes of the whole field, key included.
    pub(super) raw: &'a [u8],
    /// The bytes of the value, empty unless the field is length-delimited.
    pub(super) payload: &'a [u8],
}

/// Reads a base-128 varint at `pos`.
fn varint(data: &[u8], pos: &mut usize) -> Result<u64, String> {
    let (mut value, mut shift) = (0u64, 0u32);
    while let Some(&b) = data.get(*pos) {
        *pos += 1;
        value |= u64::from(b & 0x7f)
            .checked_shl(shift)
            .ok_or("a varint is too long")?;
        if b & 0x80 == 0 {
            return Ok(value);
        }
        shift += 7;
    }
    Err("the request ends inside a field".to_string())
}

/// The fields of an encoded message, in order.
pub(super) fn fields(data: &[u8]) -> Result<Vec<Field<'_>>, String> {
    let (mut out, mut pos) = (Vec::new(), 0);
    while pos < data.len() {
        let start = pos;
        let key = varint(data, &mut pos)?;
        let mut payload: &[u8] = &[];
        match key & 7 {
            0 => {
                varint(data, &mut pos)?;
            }
            1 => pos += 8,
            5 => pos += 4,
            2 => {
                let len = usize::try_from(varint(data, &mut pos)?).map_err(|e| e.to_string())?;
                let end = pos.checked_add(len).ok_or("a length is too large")?;
                payload = data
                    .get(pos..end)
                    .ok_or("the request ends inside a field")?;
                pos = end;
            }
            _ => return Err("the request has a field of a type it cannot read".to_string()),
        }
        let raw = data
            .get(start..pos)
            .ok_or("the request ends inside a field")?;
        out.push(Field {
            number: key >> 3,
            raw,
            payload,
        });
    }
    Ok(out)
}

/// Appends a length-delimited field.
pub(super) fn put_bytes(out: &mut Vec<u8>, number: u64, data: &[u8]) {
    let mut put = |mut v: u64| loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        out.push(if v == 0 { b } else { b | 0x80 });
        if v == 0 {
            break;
        }
    };
    put(number << 3 | 2);
    put(data.len() as u64);
    out.extend_from_slice(data);
}

/// Visits `name` after its imports, once.
fn visit(
    name: &str,
    deps: &HashMap<String, Vec<String>>,
    seen: &mut HashSet<String>,
    out: &mut Vec<String>,
) {
    if !seen.insert(name.to_string()) {
        return;
    }
    for d in deps.get(name).into_iter().flatten() {
        visit(d, deps, seen, out);
    }
    out.push(name.to_string());
}

/// Returns the request with `generate` as the files to generate and the files
/// in `order`. A file the order does not reach keeps its place at the end.
pub fn arrange(raw: &[u8], generate: &[String], order: Order<'_>) -> Result<Vec<u8>, String> {
    let all = fields(raw)?;
    let mut files: Vec<(String, &Field<'_>, Vec<String>)> = Vec::new();
    for f in all.iter().filter(|f| f.number == PROTO_FILE) {
        let d = FileDescriptorProto::decode(f.payload).map_err(|e| e.to_string())?;
        files.push((d.name().to_string(), f, d.dependency.clone()));
    }
    let wanted: Vec<String> = match order {
        Order::Given(names) => names.to_vec(),
        Order::Imports => {
            let deps: HashMap<String, Vec<String>> = files
                .iter()
                .map(|(n, _, d)| (n.clone(), d.clone()))
                .collect();
            let (mut seen, mut walked) = (HashSet::new(), Vec::new());
            for g in generate {
                visit(g, &deps, &mut seen, &mut walked);
            }
            walked
        }
    };
    let mut out = Vec::with_capacity(raw.len());
    for g in generate {
        put_bytes(&mut out, FILE_TO_GENERATE, g.as_bytes());
    }
    for f in all
        .iter()
        .filter(|f| f.number != FILE_TO_GENERATE && f.number != PROTO_FILE)
    {
        out.extend_from_slice(f.raw);
    }
    let index: HashMap<&str, usize> = files
        .iter()
        .enumerate()
        .map(|(i, f)| (f.0.as_str(), i))
        .collect();
    let mut placed = HashSet::new();
    for name in wanted
        .iter()
        .map(String::as_str)
        .chain(files.iter().map(|f| f.0.as_str()))
    {
        if let Some(&i) = index.get(name)
            && placed.insert(name)
        {
            out.extend_from_slice(files[i].1.raw);
        }
    }
    Ok(out)
}
