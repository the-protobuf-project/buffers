//! The TypeScript flatc writes, typechecked under `strict`.
//!
//! flatc exits 0 on TypeScript whose imports resolve against nothing. Its --ts
//! backend builds the namespace tree itself and writes cross-namespace references
//! as relative paths climbing back to the output root, so mirroring the source
//! tree on top of it puts a file two directories deeper than the path assumes:
//! `TS2307: Cannot find module '../../buffers/wellknown/timestamp.js'`.

use crate::drive::{groups, requests, run_flatc};
use crate::harness::render;
use crate::tools::{first_lines, require_tool, run_in, skip_toolchain, write_tree};
use std::fs;
use std::process::Command;

/// The compiler the generated code is checked with, pinned so a release cannot
/// turn the test red on a day nothing here changed.
const TSC: &str = "typescript@7.0.2";

/// The runtime every generated module imports.
const FLATBUFFERS: &str = "flatbuffers@25.9.23";

/// A consumer module: tsc treats a bare .ts entry as a script and would not resolve
/// its imports as an importing module does. The deepest types pull in the tree.
const PROBE: &str = "import { Reading } from './gen/sensors/v1/reading.js';
import { Sensor } from './gen/sensors/v1/sensor.js';
export const _p: [typeof Reading, typeof Sensor] = [Reading, Sensor];
";

/// skipLibCheck is off: the tree is reached through .d.ts-shaped declarations and
/// leaving it on skips exactly the files under test.
const TSCONFIG: &str = "{
  \"compilerOptions\": {
    \"target\": \"ES2020\",
    \"module\": \"NodeNext\",
    \"moduleResolution\": \"NodeNext\",
    \"strict\": true,
    \"noEmit\": true,
    \"skipLibCheck\": false
  },
  \"files\": [\"probe.ts\"]
}";

#[test]
fn generated_typescript_compiles() {
    let (Some(flatc), Some(npm)) = (require_tool("flatc"), require_tool("npm")) else {
        return;
    };
    let schema = write_tree(&render("flatbuffers"));
    let project = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let out = project.path().join("gen");
    // TypeScript nests by namespace: every group writes into one root.
    let reqs = requests(
        "flatbuffers",
        "ts",
        schema.path(),
        &out,
        &groups(schema.path(), ".fbs", ""),
    );
    run_flatc(&flatc, "--ts", schema.path(), &reqs);
    let mut install = Command::new(npm);
    install.args(["install", "--silent", "--no-audit", "--no-fund", "--cache"]);
    install
        .arg(project.path().join(".npm-cache"))
        .arg("--prefix")
        .arg(project.path());
    install.args([TSC, FLATBUFFERS]);
    if let Err(e) = run_in(project.path(), install) {
        return skip_toolchain(&format!(
            "cannot install {TSC} and {FLATBUFFERS}: {}",
            first_lines(&e, 4)
        ));
    }
    for (name, body) in [("probe.ts", PROBE), ("tsconfig.json", TSCONFIG)] {
        fs::write(project.path().join(name), body).unwrap_or_else(|e| panic!("write {name}: {e}"));
    }
    let mut tsc = Command::new(project.path().join("node_modules/.bin/tsc"));
    tsc.arg("-p").arg(project.path().join("tsconfig.json"));
    if let Err(e) = run_in(project.path(), tsc) {
        panic!(
            "generated TypeScript does not typecheck from its tree: {}",
            first_lines(&e, 12)
        );
    }
}
