"""Macros and constants of the test targets in this repository's BUILD files.

Only this repository's own BUILD files load this file; modules that depend on
tpp_buffers load defs.bzl and kiln.bzl.

Cargo runs a test in the directory of its crate and bakes the crate's directory
into the test with env!("CARGO_MANIFEST_DIR"). Bazel runs a test in the root of
its runfiles, so the tests that read the repository set CARGO_MANIFEST_DIR for
rustc to the package path, which is relative to that root; "../.." is then the
root of the repository, as it is under Cargo.
"""

load("@rules_rust//rust:defs.bzl", "rust_test")

# The kiln release binary, found by kiln_abi::plugintest and by the test kits
# through KILN. rootpath is relative to the runfiles root, which is the working
# directory of a test. The plugin context cache is off: it would write below the
# home directory, which a test may not do.
KILN_DATA = ["//bazel/tools:kiln"]
KILN_ENV = {
    "KILN": "$(rootpath //bazel/tools:kiln)",
    "KILN_PLUGIN_CACHE": "off",
}

# A file of the crate, so that its directory is in the runfiles: CARGO_MANIFEST_DIR/../..
# is not found through a directory that is not there.
MANIFEST_DATA = ["Cargo.toml"]

def manifest_env(package):
    """The rustc_env of a test that reads the repository through CARGO_MANIFEST_DIR.

    CARGO_TARGET_TMPDIR is where some tests make their work directories; it is
    the working directory of the test, a tree that each test has to itself.
    BUFFERS_CRATE_DIR is the crate's directory for the tests that open files of
    their crate by a path relative to the working directory (see here() in
    crates/protoc-gen-buffers/src/tests.rs). Use it with MANIFEST_DATA in data.

    Args:
      package: the path of the crate from the repository root, as in crates/buffers-core.

    Returns:
      A dict for the rustc_env attribute.
    """
    return {
        "CARGO_MANIFEST_DIR": package,
        "BUFFERS_CRATE_DIR": package,
        "CARGO_TARGET_TMPDIR": ".",
    }

def integration_tests(names, deps, proc_macro_deps, srcs = [], **kwargs):
    """One rust_test for each file tests/NAME.rs, named NAME_test, as Cargo has one crate for each.

    Args:
      names: the file names without .rs.
      deps: the dependencies of every test (the crate under test, normal and dev crates).
      proc_macro_deps: the proc-macro dependencies of every test.
      srcs: files that the tests include with #[path] or include!.
      **kwargs: more attributes for rust_test: data, env, rustc_env, tags.
    """
    for name in names:
        rust_test(
            name = name + "_test",
            srcs = ["tests/%s.rs" % name] + srcs,
            crate_root = "tests/%s.rs" % name,
            edition = "2024",
            deps = deps,
            proc_macro_deps = proc_macro_deps,
            **kwargs,
        )

def kiln_integration_tests(names, package, deps, proc_macro_deps, srcs = [], data = []):
    """integration_tests for tests that have kiln compile protos and read the baseline.

    The data is the kiln binary and //:baseline_testdata, the environment is
    KILN_ENV, and CARGO_MANIFEST_DIR is set as manifest_env does.

    Args:
      names: the file names without .rs.
      package: the path of the crate from the repository root.
      deps: the dependencies of every test.
      proc_macro_deps: the proc-macro dependencies of every test.
      srcs: files that the tests include with #[path] or include!.
      data: more files the tests read, besides the kiln binary and the baseline.
    """
    integration_tests(
        names = names,
        data = KILN_DATA + MANIFEST_DATA + ["//:baseline_testdata"] + data,
        deps = deps,
        env = KILN_ENV,
        proc_macro_deps = proc_macro_deps,
        rustc_env = manifest_env(package),
        srcs = srcs,
    )
