//! The proto files a run compiles: the ones found under the paths, or the ones
//! a descriptor set names.

use super::builtin::is_standard;
use crate::config::Config;
use crate::goio;
use buffers_core::gopath;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Where the protos are: the `proto:` section of the config.
#[derive(Debug, Clone, Default)]
pub struct Input {
    /// Directories whose .proto files are generated from; also import roots.
    pub paths: Vec<String>,
    /// More import roots, compiled but not generated from.
    pub imports: Vec<String>,
    /// A prebuilt FileDescriptorSet; when set, paths and imports are not read.
    pub descriptor_set: String,
    /// Narrows which files are generated from, by proto path.
    pub generate: Vec<String>,
}

impl Input {
    /// The input a config describes.
    pub fn of(cfg: &Config) -> Input {
        Input {
            paths: cfg.proto.paths.clone(),
            imports: cfg.proto.imports.clone(),
            descriptor_set: cfg.proto.descriptor_set.clone(),
            generate: cfg.proto.generate.clone(),
        }
    }
}

/// What to compile from source: the import roots, and each file to generate
/// with the place it is on disk.
#[derive(Debug, Clone, Default)]
pub struct SourcePlan {
    /// The paths followed by the imports, in the order a name is looked up.
    pub roots: Vec<String>,
    /// Each file to generate: its proto path, then where it is on disk, which
    /// is empty for a file that only the compiler has.
    pub files: Vec<(String, String)>,
    /// The failure of the first file that could not be found or opened. The old
    /// compiler reported it only when the files that could be opened compiled
    /// without a problem of their own.
    pub pending: Option<String>,
}

impl SourcePlan {
    /// The file on disk that the proto path `name` is, looking under each root
    /// in turn; None when it is not found or cannot be opened.
    pub fn resolve(&self, name: &str) -> Option<String> {
        resolve(&self.roots, name).ok().flatten()
    }
}

/// The first root that holds `name`, as a path on disk, found the way the old
/// compiler's source resolver found it: a root without the file is passed over,
/// any other failure to open it ends the search (a root that is itself a file
/// is "not a directory"), and a directory is found but cannot be read. The
/// sentence of a failure has no `compile:` in front.
pub fn resolve(roots: &[String], name: &str) -> Result<Option<String>, String> {
    for root in roots {
        let at = gopath::join(&[root, name]);
        match fs::File::open(&at) {
            Ok(f) if f.metadata().is_ok_and(|m| m.is_dir()) => {
                return Err(format!("read {at}: is a directory"));
            }
            Ok(_) => return Ok(Some(at)),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(format!("open {at}: {}", goio::reason(&e))),
        }
    }
    Ok(None)
}

/// Plans a compile from source: discovers the files, or takes the ones the
/// config names, and finds each on disk.
pub fn plan_source(input: &Input) -> Result<SourcePlan, String> {
    if input.paths.is_empty() {
        return Err("no proto paths given".to_string());
    }
    let roots: Vec<String> = input.paths.iter().chain(&input.imports).cloned().collect();
    let mut targets = discover(&input.paths)?;
    if targets.is_empty() {
        return Err(format!("no .proto files under {}", input.paths.join(", ")));
    }
    if !input.generate.is_empty() {
        targets = input.generate.clone();
    }
    let mut files = Vec::new();
    let mut pending = None;
    for name in targets {
        let failed = match resolve(&roots, &name) {
            Ok(Some(disk)) => {
                files.push((name, disk));
                continue;
            }
            Ok(None) if is_standard(&name) => {
                files.push((name, String::new()));
                continue;
            }
            Ok(None) => {
                let last = roots.last().map_or("", String::as_str);
                let at = gopath::join(&[last, &name]);
                format!("compile: open {at}: no such file or directory")
            }
            Err(e) => format!("compile: {e}"),
        };
        pending.get_or_insert(failed);
    }
    Ok(SourcePlan {
        roots,
        files,
        pending,
    })
}

/// Finds every .proto under the roots, as paths relative to the root that holds
/// them, which is how an import is spelled. A path under two roots is listed
/// once. The result is sorted.
pub fn discover(roots: &[String]) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for root in roots {
        let fail = |e: String| format!("scan {root}: {e}");
        let meta = fs::symlink_metadata(root)
            .map_err(|e| fail(format!("lstat {root}: {}", goio::reason(&e))))?;
        if !meta.is_dir() {
            // A root that is a file is visited as itself, relative to itself.
            if root.ends_with(".proto") && !out.iter().any(|o| o == ".") {
                out.push(".".to_string());
            }
            continue;
        }
        let mut found = Vec::new();
        walk(Path::new(root), "", &mut found).map_err(fail)?;
        for rel in found {
            if !out.contains(&rel) {
                out.push(rel);
            }
        }
    }
    out.sort();
    Ok(out)
}

/// Collects the .proto files below `dir`, which is `rel` below the root. A
/// symbolic link is not followed.
fn walk(dir: &Path, rel: &str, found: &mut Vec<String>) -> Result<(), String> {
    let shown = dir.to_string_lossy();
    let entries = fs::read_dir(dir).map_err(|e| format!("open {shown}: {}", goio::reason(&e)))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("readdirent {shown}: {}", goio::reason(&e)))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let below = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
        if is_dir {
            walk(&entry.path(), &below, found)?;
        } else if name.rfind('.').is_some_and(|i| &name[i..] == ".proto") {
            found.push(below);
        }
    }
    Ok(())
}

/// Reports whether a path is a well-known or vendored schema that a run compiles
/// against but never generates for. The list is by prefix and deliberately short.
pub fn is_dependency_only(path: &str) -> bool {
    const PREFIXES: [&str; 7] = [
        "google/protobuf/",
        "google/api/",
        "google/rpc/",
        "google/type/",
        "google/longrunning/",
        "buffers/v1/",
        "buf/validate/",
    ];
    PREFIXES.iter().any(|p| path.starts_with(p))
}
