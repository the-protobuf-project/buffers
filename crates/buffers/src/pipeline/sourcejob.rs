//! What kiln is run over for protos on disk, and what the request is changed by.

use super::builtin;
use super::inputs::SourcePlan;
use super::kiln::Job;
use super::twin::Twin;
use buffers_core::gopath;
use std::path::Path;

/// The name kiln gives the file at `disk`: its path below the first import
/// root that holds it.
fn kiln_name(roots: &[String], disk: &str) -> Option<String> {
    roots.iter().find_map(|r| {
        let root = gopath::clean(r);
        match root.as_str() {
            "." => Some(disk.to_string()),
            _ => disk.strip_prefix(&format!("{root}/")).map(String::from),
        }
    })
}

/// What kiln is run over for a source plan, and what the request is changed by.
pub(super) struct Prepared {
    pub(super) job: Job,
    pub(super) rename: Vec<(String, String)>,
    pub(super) drop: Vec<String>,
    /// Two spellings of one file, when the files to generate hold them.
    pub(super) twin: Option<Twin>,
}

/// The files of a source plan as kiln is run over them.
pub(super) fn source_job(source: &SourcePlan, dir: &Path) -> Result<Prepared, String> {
    let mut job = Job {
        roots: source.roots.clone(),
        inputs: Vec::new(),
    };
    let (mut rename, mut built_in) = (Vec::new(), Vec::new());
    let (mut twin, mut copy_of) = (None, String::new());
    for (i, (name, disk)) in source.files.iter().enumerate() {
        if disk.is_empty() {
            built_in.push(name.clone());
            continue;
        }
        let same = source.files[..i]
            .iter()
            .find(|(n, d)| d == disk && n != name);
        let k = kiln_name(&source.roots, disk);
        if let (Some((first, _)), None) = (same, &twin) {
            twin = Some(Twin::new(first, name, k.as_deref().unwrap_or(disk)));
            copy_of = disk.clone();
            continue;
        }
        job.inputs.push(disk.clone());
        match k {
            Some(k) if k != *name && !rename.iter().any(|(f, _)| *f == k) => {
                rename.push((k, name.clone()));
            }
            _ => {}
        }
    }
    if twin.is_some() {
        let (root, copy) = Twin::write_copy(dir, &copy_of)?;
        job.roots.push(root);
        job.inputs.push(copy);
    }
    let mut drop = Vec::new();
    if !built_in.is_empty() {
        let (root, stub) = builtin::write_stub(dir, &built_in)?;
        job.roots.push(root);
        job.inputs.push(stub);
        drop.push(builtin::STUB.to_string());
    }
    Ok(Prepared {
        job,
        rename,
        drop,
        twin,
    })
}
