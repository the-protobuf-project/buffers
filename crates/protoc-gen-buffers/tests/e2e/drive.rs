//! Replays the plan of the toolchain crate by hand, the way the Go tests do, so
//! that the flags the plan produced are what is asserted and not a runner.

use crate::tools::{first_lines, run_in, schema_files};
use buffers_langs::{Group, Request, group_files, plan};
use std::fs;
use std::path::Path;
use std::process::Command;

/// The module of the generated Go.
pub const MODULE: &str = "example.com/gen";

/// The schema files of `dir` grouped by directory, as the CLI groups them.
pub fn groups(dir: &Path, ext: &str, go_module: &str) -> Vec<Group> {
    let files = schema_files(dir, ext);
    group_files(&files)
        .into_iter()
        .map(|(dir, files)| Group {
            dir,
            files,
            go_module: go_module.into(),
            ..Group::default()
        })
        .collect()
}

/// The requests the CLI would run for a target and a language.
pub fn requests(
    target: &str,
    lang: &str,
    schema: &Path,
    out: &Path,
    groups: &[Group],
) -> Vec<Request> {
    plan(
        target,
        lang,
        &schema.to_string_lossy(),
        &out.to_string_lossy(),
        groups,
    )
}

/// Runs flatc once per request, with `flag` naming the language.
pub fn run_flatc(flatc: &Path, flag: &str, schema: &Path, reqs: &[Request]) {
    for req in reqs {
        let mut cmd = Command::new(flatc);
        cmd.args([flag, "-o", &req.out_dir, "-I"]).arg(schema);
        cmd.args(&req.flags).args(&req.files);
        if let Err(e) = run_in(schema, cmd) {
            panic!("flatc {flag}: {e}");
        }
    }
}

/// Runs thrift once per file, since it takes exactly one input.
pub fn run_thrift(thrift: &Path, lang: &str, schema: &Path, reqs: &[Request]) {
    for req in reqs {
        for file in &req.files {
            let mut generator = lang.to_string();
            if !req.options.is_empty() {
                generator = format!("{generator}:{}", req.options.join(","));
            }
            let mut cmd = Command::new(thrift);
            cmd.args(["--gen", &generator, "-out", &req.out_dir, "-I"])
                .arg(schema)
                .arg(file);
            if let Err(e) = run_in(schema, cmd) {
                panic!("thrift --gen {generator}: {e}");
            }
        }
    }
}

/// Builds generated Go with the real go tool. Returns false when the module proxy
/// cannot be reached, which skips the test. `strict` makes every other `go mod
/// tidy` failure fail the test; otherwise any tidy failure is a skip.
pub fn build_go(go: &Path, out: &Path, strict: bool) -> bool {
    let gomod = format!("module {MODULE}\n\ngo 1.26\n");
    fs::write(out.join("go.mod"), gomod).unwrap_or_else(|e| panic!("write go.mod: {e}"));
    let flags = std::env::var("GOFLAGS").unwrap_or_default();
    let mut tidy = Command::new(go);
    tidy.args(["mod", "tidy"])
        .env("GOFLAGS", format!("{flags} -mod=mod").trim());
    if let Err(e) = run_in(out, tidy) {
        assert!(
            !strict || offline(&e),
            "go mod tidy rejected the generated Go: {}",
            first_lines(&e, 12)
        );
        println!(
            "skipped: cannot resolve the runtime: {}",
            first_lines(&e, 4)
        );
        return false;
    }
    let mut build = Command::new(go);
    build.args(["build", "./..."]);
    if let Err(e) = run_in(out, build) {
        panic!("generated Go does not compile: {}", first_lines(&e, 12));
    }
    true
}

/// Whether a failure of `go mod tidy` was the network and not the code. The exit
/// code is 1 either way, so the message says: an unreachable proxy names a
/// transport failure, unresolvable generated code names the package.
pub fn offline(output: &str) -> bool {
    [
        "dial tcp",
        "no such host",
        "connection refused",
        "i/o timeout",
        "TLS handshake timeout",
        "proxy.golang.org: ",
        "network is unreachable",
    ]
    .iter()
    .any(|m| output.contains(m))
}
