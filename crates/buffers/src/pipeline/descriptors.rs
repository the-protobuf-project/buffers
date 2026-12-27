//! Cuts descriptor sets out of the plugin request, one for each file asked for.

use super::request::{PROTO_FILE, fields, put_bytes};
use buffers_langs::DescriptorSet;
use kiln_abi::google::protobuf::FileDescriptorProto;
use kiln_abi::prost::Message;
use std::collections::{HashMap, HashSet};

/// The field of `FileDescriptorSet` that holds the files.
const FILE: u64 = 1;

/// A file of the request: its encoded descriptor and the paths it imports.
type Files<'a> = HashMap<String, (&'a [u8], Vec<String>)>;

/// Appends `name` after everything it imports, once.
fn put(name: &str, files: &Files<'_>, seen: &mut HashSet<String>, out: &mut Vec<u8>) {
    let Some((raw, imports)) = files.get(name) else {
        return;
    };
    if seen.insert(name.to_string()) {
        for i in imports {
            put(i, files, seen, out);
        }
        put_bytes(out, FILE, raw);
    }
}

/// The descriptor set of each file of `names` that the request has, in that order.
/// A set holds what the file imports first and the file itself last, each as it is
/// encoded in the request.
pub fn descriptor_sets(request: &[u8], names: &[String]) -> Result<Vec<DescriptorSet>, String> {
    let all = fields(request)?;
    let mut files = Files::new();
    for f in all.iter().filter(|f| f.number == PROTO_FILE) {
        let d = FileDescriptorProto::decode(f.payload).map_err(|e| e.to_string())?;
        files.insert(d.name().to_string(), (f.payload, d.dependency));
    }
    let known = names.iter().filter(|n| files.contains_key(*n));
    Ok(known
        .map(|name| {
            let mut bytes = Vec::new();
            put(name, &files, &mut HashSet::new(), &mut bytes);
            DescriptorSet {
                path: name.clone(),
                bytes,
            }
        })
        .collect())
}
