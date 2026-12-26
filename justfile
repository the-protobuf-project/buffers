# buffers dev tasks — run `just` (or `just --list`) to see recipes.
#
# Common flows:
#   just dev        # build+install both binaries, test, regen examples with them
#   just ci         # what CI verifies: lint, build, test (mutates nothing)
#   just regen      # rewrite every committed artifact: stubs, goldens, examples
#
# Requires: go, buf, protoc-gen-go (for `stubs`). The `langs` recipe additionally
# needs flatc and capnp on PATH; it is not part of `ci`, because a schema this
# repository emits is verified by golden comparison, and whether a third-party
# compiler accepts it is a separate claim tested by `just langs`.

# Dev binaries are built into ./bin and that dir is prepended to PATH for buf, so
# a brew/global protoc-gen-buffers never shadows the build under test.
bin := justfile_directory() / "bin"

# -buildvcs=false stamps the generated-file version banner as "dev" (matching the
# committed goldens/examples) instead of the git tag + "+dirty" working-tree
# version, so regeneration doesn't churn every banner line.
_flags := "-buildvcs=false"

# List recipes (default when you run bare `just`).
_default:
    @just --list

# Build both binaries into ./bin (version banner: "dev").
build:
    mkdir -p {{bin}}
    go build {{_flags}} -o {{bin}}/protoc-gen-buffers ./plugin/cmd/protoc-gen-buffers
    go build {{_flags}} -o {{bin}}/buffers ./plugin/cmd/buffers

# Install both binaries onto your Go bin (GOBIN) for use in other projects.
install:
    go install {{_flags}} ./plugin/cmd/protoc-gen-buffers
    go install {{_flags}} ./plugin/cmd/buffers

# Show every protoc-gen-buffers on PATH, in resolution order, with versions.
which:
    @for p in $(which -a protoc-gen-buffers 2>/dev/null); do printf '%s\t' "$p"; "$p" --version; done || echo "none on PATH (run: just install)"

# Regenerate the buffers.v1 option Go stubs into plugin/pb/bufferspbv1.
stubs:
    buf generate

# Format Go sources in place.
fmt:
    gofmt -w plugin

# Static checks: gofmt, vet, golangci-lint, buf lint, api-linter (mutates nothing).
#
# This is what .github/workflows/lint.yaml runs, in the same order, so a green
# `just lint` means a green Lint workflow.
[doc("House rules: every file under 200 lines, every declaration documented.")]
audit:
    ./scripts/audit.sh

[doc("Static checks: gofmt, vet, golangci-lint, buf lint, api-linter, house rules.")]
lint: aip audit
    @test -z "$(gofmt -l plugin)" || { echo "unformatted files (run: just fmt):"; gofmt -l plugin; exit 1; }
    go vet ./...
    golangci-lint run ./...
    buf lint

# Run the Google API linter over every proto this repository owns.
#
# No config file, no disabled rule. buffers generates schemas *from* AIP-shaped
# protos; a vocabulary that did not itself pass would be holding its users to a
# bar it ducks. Requires api-linter:
#   go install github.com/googleapis/api-linter/cmd/api-linter@latest
[doc("Run the Google API linter over every proto here (zero findings, no suppressions).")]
aip:
    ./scripts/aip.sh

# Run unit + golden tests.
[doc("Run unit, golden and toolchain tests.")]
test:
    go test ./...

# Rewrite the golden fixtures to whatever the current build produces. Review the
# diff — a change here is a change to every consumer's wire format.
[doc("Rewrite the golden fixtures to what the current build produces.")]
golden:
    go test ./... -update

# Render the example protos into examples/generated with the build under test.
[doc("Render the example protos with the build under test.")]
examples: build
    PATH="{{bin}}:$PATH" buf generate --template buf.gen.example.yaml

# Compile the emitted schemas with the real toolchains. Not part of `ci`: it
# needs flatc and capnp installed, and it tests *their* acceptance of the output
# rather than this repository's determinism.
[doc("Compile the emitted schema with the real flatc and capnp.")]
langs: examples
    PATH="{{bin}}:$PATH" buffers generate --config examples/buffers.yaml

# Everything CI runs, minus the platform build matrix.
#
# The reproducibility gates are included because they are the two most common
# ways to push a red build: regenerating the examples or the descriptor set
# without committing the result.
[doc("Everything CI checks, minus the platform build matrix.")]
ci: lint build test
    @buf build examples/proto -o examples/descriptors.binpb --as-file-descriptor-set
    @git diff --exit-code -- examples/descriptors.binpb \
        || { echo "examples/descriptors.binpb is stale — commit the rebuild"; exit 1; }
    @go run ./plugin/cmd/buffers generate --config examples/buffers.yaml >/dev/null
    @git diff --exit-code -- examples/generated/ \
        || { echo "examples/generated is stale — run 'just examples' and commit"; exit 1; }
    @go run ./plugin/cmd/buffers verify --config examples/buffers.yaml

# The full local loop.
dev: install test examples

# Rewrite every committed artifact.
regen: stubs golden examples

# ---- Rust port (Cargo workspace at the repo root) ---------------------------
#
# These sit beside the Go recipes, which stay until the Go build is removed.
# They need the toolchain pinned in rust-toolchain.toml and kiln 0.4.4 (set KILN
# to its path for the recipes that run kiln). Each CI job of rust.yaml,
# rust-checks.yaml and rust-baseline.yaml runs the same line as its recipe here.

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
    sh scripts/aip.sh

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
