//! The Go the Thrift compiler writes, compiled.
//!
//! The Thrift compiler also exits 0 on Go it cannot resolve: without
//! package_prefix it writes a cross-package reference as `import "wellknown"`,
//! which fails with "package wellknown is not in std", as flatc does without
//! --go-module-name. The only check that notices is a build.

use crate::drive::{MODULE, build_go, groups, requests, run_thrift};
use crate::harness::render;
use crate::tools::{require_tool, write_tree};

#[test]
fn generated_thrift_go_compiles() {
    let (Some(thrift), Some(go)) = (require_tool("thrift"), require_tool("go")) else {
        return;
    };
    let schema = write_tree(&render("thrift"));
    let out = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let reqs = requests(
        "thrift",
        "go",
        schema.path(),
        out.path(),
        &groups(schema.path(), ".thrift", MODULE),
    );
    run_thrift(&thrift, "go", schema.path(), &reqs);
    // Only an unreachable proxy skips: tidy also fails on imports that resolve
    // against nothing, which is the defect this test is for.
    build_go(&go, out.path(), true);
}
