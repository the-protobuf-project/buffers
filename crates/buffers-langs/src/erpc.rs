//! The command line of erpcgen, and the two things it does not say about Java.
//!
//! erpcgen refuses a `uint64` for Java without naming the field, and writes Java for
//! a union that sends nothing of it, with exit status 0. Both are refused here first,
//! with the line of the schema.

use crate::error::{Error, go_quote};
use crate::gopath::join;
use crate::request::Request;
use crate::tables::{get, keys};

/// What erpcgen calls each language.
const GENERATORS: &[(&str, &str)] = &[("c", "c"), ("java", "java"), ("python", "py")];

/// Builds an erpcgen command line.
pub(crate) fn args(r: &Request) -> Result<Vec<String>, Error> {
    let Some(generator) = get(GENERATORS, &r.language) else {
        return Err(Error::new(format!(
            "erpcgen has no generator for {}; it supports: {}",
            go_quote(&r.language),
            keys(GENERATORS)
        )));
    };
    if r.language == "java" {
        for f in &r.files {
            java_can_have(&r.schema_dir, f)?;
        }
    }
    let mut args: Vec<String> = ["-g", generator, "-o", &r.out_dir, "-I", &r.schema_dir]
        .map(String::from)
        .to_vec();
    args.extend(r.flags.iter().cloned());
    args.extend(r.files.iter().cloned());
    Ok(args)
}

/// Refuses a schema that erpcgen cannot turn into working Java.
fn java_can_have(dir: &str, file: &str) -> Result<(), Error> {
    let path = join(dir, file);
    let text =
        std::fs::read_to_string(&path).map_err(|e| Error::new(format!("read {path}: {e}")))?;
    let mut holder = "";
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix("struct ") {
            holder = name.trim_end_matches(" {");
        }
        let what = if line.starts_with("///") {
            continue;
        } else if line.starts_with("union (") {
            "a union, which is a oneof in the proto: erpcgen writes Java that does not send it"
        } else if line.split(['<', '>', '[', ' ']).any(|w| w == "uint64") {
            "a uint64, which erpcgen has not for Java"
        } else {
            continue;
        };
        return Err(Error::new(format!(
            "{file}:{}: {holder} has {what}\n    fix: leave the field, or the service, out of eRPC with targets in its buffers.v1 option, or take java out of the languages",
            i + 1
        )));
    }
    Ok(())
}
