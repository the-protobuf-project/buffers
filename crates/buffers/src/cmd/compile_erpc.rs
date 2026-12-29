//! Has erpcgen write the clients and servers of the eRPC program.

use crate::config::{Config, Entry};
use crate::pipeline::FileMeta;
use buffers_langs as langs;
use std::io::Write;

/// The package around the Python modules, one for each service. They import each other
/// with `..`, so they work only inside a package, and `erpc-python` cannot be a name of one.
const PYTHON_PACKAGE: &str = "services";

/// Runs erpcgen once for each language. The program holds the services of every proto,
/// so Java gets the package of the first proto with an eRPC service, and its directory:
/// erpcgen writes the package into the files and not into the path.
pub fn compile_erpc(
    out: &mut dyn Write,
    cfg: &Config,
    e: &Entry,
    languages: &[String],
    schema: &[String],
    files: &[FileMeta],
) -> Result<(), String> {
    let package = files.iter().find(|f| f.erpc).map(|f| &f.jvm_package);
    for l in languages {
        let target_out = cfg.lang_dir(e, l);
        let mut request = langs::Request {
            target: e.target.clone(),
            language: l.clone(),
            schema_dir: cfg.out_dir(e),
            out_dir: target_out.clone(),
            files: schema.to_vec(),
            ..langs::Request::default()
        };
        match l.as_str() {
            "java" => {
                if let Some(p) = package.filter(|p| !p.is_empty()) {
                    request.flags = vec!["-p".into(), p.clone()];
                    request.out_dir = format!("{target_out}/{}", p.replace('.', "/"));
                }
            }
            "python" => request.out_dir = format!("{target_out}/{PYTHON_PACKAGE}"),
            _ => {}
        }
        langs::run(&request).map_err(|x| x.to_string())?;
        let _ = writeln!(out, "{:<12} -> {target_out} ({l})", e.target);
    }
    Ok(())
}
