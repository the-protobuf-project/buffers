# buffers dev tasks — run `just` (or `just --list`) to see recipes.
#
# Common flows:
#   just ci         # most of what CI verifies: lint, tests, examples (mutates nothing)
#   just regen      # rewrite the committed artifacts: Go stubs, descriptor set, examples
#
# Needs the toolchain pinned in rust-toolchain.toml and kiln 0.4.4 (on PATH, or KILN
# set to its path). `stubs` needs buf and protoc-gen-go; `examples` needs buf;
# `langs` and `ci` need flatc, capnp, thrift, capnpc-go and capnpc-rust.

# List recipes (default when you run bare `just`).
_default:
    @just --list

# Regenerate the buffers.v1 option Go stubs into plugin/pb/bufferspbv1.
stubs:
    buf generate

# Rebuild the committed descriptor set of the example protos.
descriptors:
    buf build examples/proto -o examples/descriptors.binpb --as-file-descriptor-set

# target/debug is put first on PATH, so an installed plugin cannot shadow the build.
[doc("Render the example protos into examples/generated with the build under test.")]
examples: rust-build
    PATH="{{justfile_directory()}}/target/debug:$PATH" buf generate --template buf.gen.example.yaml

# It tests that the compilers accept the output, not that the output is the same.
[doc("Compile the example schemas with the real flatc, capnp and thrift.")]
langs: rust-build
    target/debug/buffers generate --config examples/buffers.yaml

# Rewrite the committed artifacts. No recipe rewrites a golden file.
regen: stubs descriptors examples

# The reproducibility gates are in it because they are the two most common ways to
# push a red build: a change to the examples or the descriptor set not committed.
[doc("Lint, tests, and the committed examples are current.")]
ci: rust-lint rust-aip rust-audit rust-script-tests rust-go-stubs rust-test-strict rust-plugin-test descriptors langs
    buf lint
    @git diff --exit-code -- examples/descriptors.binpb examples/generated/ \
        || { echo "examples are stale — commit the rebuild"; exit 1; }
    target/debug/buffers verify --config examples/buffers.yaml

# Build both Rust binaries into target/debug.
[doc("Build both Rust binaries into target/debug.")]
rust-build:
    cargo build --workspace --locked

# rustfmt over the whole workspace.
[doc("cargo fmt --all --check")]
rust-fmt:
    cargo fmt --all --check

# clippy over every target, warnings are errors.
[doc("cargo clippy, warnings are errors.")]
rust-clippy:
    cargo clippy --workspace --all-targets --locked -- -D warnings

# Run the Rust tests; a toolchain test skips when its compiler is missing.
[doc("Run the Rust tests; a toolchain test skips when its compiler is missing.")]
rust-test:
    cargo test --workspace --locked

# The same, as CI runs it: a missing compiler fails (flatc, capnp, thrift, capnpc-go, capnpc-rust, go, node/npm).
[doc("Run the Rust tests; a missing compiler fails the test.")]
rust-test-strict:
    BUFFERS_REQUIRE_TOOLCHAINS=1 cargo test --workspace --locked

# kiln's own test of the plugin (needs KILN, or kiln 0.4.4 on PATH).
[doc("kiln plugin test of crates/protoc-gen-buffers (needs kiln 0.4.4).")]
rust-plugin-test:
    kiln plugin test crates/protoc-gen-buffers

# kiln -D warnings over the protos, no rule turned off (needs KILN).
[doc("AIP lint of the protos with kiln -D warnings (needs KILN).")]
rust-aip:
    bash scripts/aip.sh

# The hand-written prost types equal the protos (needs KILN, jq).
[doc("crates/buffers-core/src/pb equals protobuf/buffers/v1 (needs KILN, jq).")]
rust-check-pb:
    sh scripts/check-pb.sh

# House rules and file length.
[doc("House rules (doc comments, no unsafe, no unwrap) and the 200-line limit.")]
rust-audit:
    bash scripts/audit.sh
    bash scripts/check-lines.sh

# Every tests/*.rs of a crate is a Bazel test target, and the accepted-differences check holds.
[doc("Bazel targets name every test file; self-test of scripts/baseline/accepted.sh.")]
rust-script-tests:
    sh scripts/check-bazel-tests.sh
    sh scripts/baseline/accepted-selftest.sh

# The Go option stubs equal those of v0.2.4 (needs go and the tag v0.2.4).
[doc("The Go option stubs are as in v0.2.4.")]
rust-go-stubs:
    sh scripts/check-go-stubs.sh

# Advisories, licenses, bans and sources (cargo-deny 0.22.3, see scripts/release/ci-lint-tools.sh).
[doc("cargo deny check")]
rust-deny:
    cargo deny check

# Lint the workflows and every shell script.
[doc("actionlint and shellcheck over the workflows and every .sh file.")]
rust-actionlint:
    actionlint
    git ls-files '*.sh' | xargs shellcheck

# Static checks for the Rust code: rustfmt, clippy, cargo deny.
[doc("Rust static checks: rustfmt, clippy -D warnings, cargo deny.")]
rust-lint: rust-fmt rust-clippy rust-deny

# Compare the Rust binaries with the output v0.2.4 was recorded to produce. Needs
# KILN (0.4.4), protoc 37.0 and buf 1.76.0; the md- runs also need the recorded flatc,
# capnp and thrift. Only the runs listed in testdata/accepted-differences.tsv may differ, and
# only as their KIND says; a listed run that no longer differs fails too (docs/differences.md).
[doc("Compare the Rust binaries with the recorded v0.2.4 baseline (needs KILN, protoc, buf).")]
rust-baseline: rust-build
    sh scripts/diff-baseline.sh target/debug

# Build the v0.2.4 Go binaries as the baseline was built (needs go and the tag), into OUT.
[doc("Build the v0.2.4 Go binaries into OUT.")]
rust-build-old OUT="target/old-v0.2.4":
    sh scripts/release/build-old.sh v0.2.4 {{OUT}}

# Old and new binaries on the same protos, live (needs KILN, protoc, buf). A thrift file
# with the same declarations in another order is REORDERED (H16), not a failure.
[doc("scripts/same-output.sh with the v0.2.4 Go binaries and the Rust ones.")]
rust-same-output: rust-build rust-build-old
    sh scripts/same-output.sh target/old-v0.2.4 target/debug
