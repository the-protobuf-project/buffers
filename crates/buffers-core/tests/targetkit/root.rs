// Included at the root of a test crate with `include!("targetkit/root.rs");`.
//
// The kit runs the plugin's own shell (parameters, Go import path rules, ledger
// file, diagnostics) on the request of every baseline run, so a run that the
// shell refuses before any target is reached is compared on its error too. The
// shell's source files are used as they are, and the shell modules name each
// other as `crate::...`, so they must sit at the root of the test crate; that
// is why this file is included and is not a module. `seam` is the plugin's own
// seam, the one place where the graph and the targets are called.

#[path = "mod.rs"]
mod targetkit;
#[path = "../model/mod.rs"]
mod model;
#[allow(dead_code)]
#[path = "../../../protoc-gen-buffers/src/seam.rs"]
mod seam;
#[allow(dead_code)]
#[path = "../../../protoc-gen-buffers/src/params.rs"]
mod params;
#[allow(dead_code)]
#[path = "../../../protoc-gen-buffers/src/gopath.rs"]
mod gopath;
#[allow(dead_code)]
#[path = "../../../protoc-gen-buffers/src/gopkg.rs"]
mod gopkg;
#[allow(dead_code)]
#[path = "../../../protoc-gen-buffers/src/lockfile.rs"]
mod lockfile;
#[allow(dead_code)]
#[path = "../../../protoc-gen-buffers/src/output.rs"]
mod output;
#[allow(dead_code)]
#[path = "../../../protoc-gen-buffers/src/generate.rs"]
mod generate;
#[allow(dead_code)]
#[path = "../../../protoc-gen-buffers/src/run.rs"]
mod run;
