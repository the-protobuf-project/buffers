//! Asks a toolchain what it can do, rather than assuming.
//!
//! The flag this exists for is `--go-module-name`, added to flatc in November 2022
//! and absent from anything older, including the 2.0.8 that Ubuntu still ships.
//! Passing it to a flatc that predates it is a hard error ("unknown commandline
//! argument"), and omitting it is not free either: it supplies the module root
//! that makes a generated Go package's cross-file imports resolve.
//!
//! A version comparison would be the obvious check and a bad one. flatc's
//! numbering changed schemes partway through, so 2.0.8 is newer than 1.12 and
//! older than 23.1.4. Asking the binary what flags it accepts has no such failure
//! mode.

use crate::fsx::look_path;
use std::collections::HashMap;
use std::process::Command;
use std::sync::{Mutex, OnceLock};

/// Explains what an older flatc costs and how to fix it.
pub const GO_MODULE_FLAG_HINT: &str = "this flatc predates --go-module-name (added in flatbuffers 23.1.4); \
generated Go will import cross-package types by bare namespace path, which resolves \
against no module. Upgrade flatc, or keep the schema to one package.";

/// Reports whether the flatc at the given path accepts a flag.
///
/// One `flatc --help` is run per binary per process. A flatc that cannot be run
/// reports false, the safe answer: the caller omits the flag and the invocation
/// fails on its own terms. The usage text goes to stdout and the exit may be
/// non-zero, so only the output is read.
pub(crate) fn flatc_supports(binary: &str, flag: &str) -> bool {
    static CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut cache = match cache.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    let help = cache.entry(binary.to_string()).or_insert_with(|| {
        match Command::new(binary).arg("--help").output() {
            Ok(out) => {
                let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
                text.push_str(&String::from_utf8_lossy(&out.stderr));
                text
            }
            Err(_) => String::new(),
        }
    });
    help.contains(flag)
}

/// Reports whether the installed flatc accepts `--go-module-name`, which is what
/// makes generated Go's cross-package imports resolvable.
pub fn flatc_supports_go_module() -> bool {
    match look_path("flatc") {
        Some(path) => flatc_supports(&path.to_string_lossy(), "--go-module-name"),
        None => false,
    }
}
