# Buffers on kiln

For maintainers. buffers is written in Rust, on [kiln](https://github.com/the-protobuf-project/kiln) 0.4.4 (kiln-abi =0.4.4). It was Go, on protokit, up to v0.2.4. The output did not change; [differences.md](differences.md) lists every place where something did. The other documents: [languages.md](languages.md) (every language cell), [test-table.md](test-table.md), [timing.md](timing.md) and [out-of-scope.md](out-of-scope.md).

## Crate layout

| Crate | Kind | What is in it |
|---|---|---|
| [`crates/buffers-core`](../crates/buffers-core/src/lib.rs) | library | `options` and `pb` (the buffers.v1 options and the hand-written prost types of `protobuf/buffers/v1`), `graph` (kiln's IR to the message graph, with every field pinned to a slot), `ledger` (slot derivation, precedence of pin, ledger and derivation, `buffers.lock`), `diag` (rules, `strict=`, rendering), `targets` (flatbuffers, capnp, thrift, ros, wire), and the small shared parts: `naming`, `emit` (the line writer), `provenance` (the file header), `wellknown`, `capnpid`, and `goio`, `gopath`, `gopkg` and `gosort`, which keep Go's wording of I/O errors, its path rules, the Go import path rules of protogen and the order its unstable `sort.Slice` gives |
| [`crates/buffers-langs`](../crates/buffers-langs/src/lib.rs) | library | the drivers of flatc, capnp and thrift, and of flatcc (optional: only flatbuffers C needs it; flatc has no C generator), the layout fixes, the Go file renames and the install hints. It does not use the graph, and the plugin does not depend on it, so that the plugin never starts a compiler |
| [`crates/protoc-gen-buffers`](../crates/protoc-gen-buffers/src/main.rs) | binary | the plugin: the parameters, the Go import path rules, the ledger file, the diagnostics. `testdata/` holds the cases of `kiln plugin test`, `tests/e2e/` the end-to-end tests |
| [`crates/buffers`](../crates/buffers/src/lib.rs) | binary | the command: clap commands, `buffers.yaml`, and the pipeline that runs kiln and builds the model |

Around them: `protobuf/buffers/v1` (the vocabulary), `plugin/pb/bufferspbv1` (its Go stubs, the one Go package left), `bazel/`, `e2e/` and `.bcr/` (the Bazel module and its test module), `scripts/`, `testdata/_baseline` (the recording of v0.2.4) and `examples/`.

## What replaces each part of protokit

| Was | Is |
|---|---|
| `protokit/buffers`: the message graph (`build*`, `message`, `enum`, `service`, `oneof`, `kind*`, `layout`) | `buffers-core/src/graph`, built from the IR of kiln-abi |
| `protokit/buffers`: `ordinal*`, `slots`, `lock*`, `capnpid` | `buffers-core/src/ledger`, `capnpid.rs` |
| `protokit/buffers`: `diag*` | `buffers-core/src/diag` |
| `protokit/buffers`: `annotations`, `vocab`, `extension`, `options_aip`; `plugin/factory/vocab` | `buffers-core/src/options` and `pb` |
| `protokit/buffers`: `wellknown` | `buffers-core/src/wellknown.rs` |
| `protokit/header`; `plugin/factory/provenance` | `kiln_abi::header`, under `provenance.rs` |
| `protokit/naming` | `kiln_abi::naming` for the four helpers on which it agrees with protokit's own test table (`naming/protokit.rs`, checked by `tests/naming_protokit.rs`); Pascal, camel and screaming snake case are ported in `naming/names.rs` |
| `protokit/factory`: `Source`, `Target`, `Registry`; `plugin/factory/coreir`, `registry` | the `Target` enum of `targets/mod.rs`; the graph is built once and each target renders from it |
| `plugin/factory/target/*` | `buffers-core/src/targets/*`; `target/langs` is `buffers-langs`; `target/emit` is `emit` |
| protogen, the library of every Go plugin | `kiln_abi::plugin` (the request, the response, finding kiln under protoc and buf) and, for what protogen did to the parameters, `protoc-gen-buffers/src/params.rs` |
| protogen: the Go-file rules (the Go import path of a file, the package name, the refusals) | `buffers-core/src/gopkg`; the plugin (`protoc-gen-buffers/src/gopkg.rs`) and the command (`crates/buffers/src/pipeline`) both call it |
| protocompile (`plugin/factory/source`) | kiln, started by `crates/buffers/src/pipeline` |
| cobra; `plugin/factory/config` | clap; `crates/buffers/src/config` |
| yaml.v3 | serde-saphyr to read; a hand-written emitter for `buffers.lock` (`ledger/emit.rs`), so that the bytes are promised |
| protokit's template helper | none: a target writes into a string with `write!` |
| the Go test harness and `-update` | `cargo test` and `kiln plugin test`; no test rewrites a golden ([test-table.md](test-table.md)) |

## Where the port reads the descriptors

kiln's IR answers everything the graph needs but three things. They are read from the descriptors of the request in one module, [`graph/oneof_gap.rs`](../crates/buffers-core/src/graph/oneof_gap.rs) (with the byte reader of `graph/wire.rs`), and nowhere else:

1. **The `(buffers.v1.oneof)` option** (extension 53005 of `OneofOptions`). kiln's `Oneof` has a name, a synthetic flag and a discriminator, and no options. The graph reads the bytes of the request as they came, because the decoded descriptors lose custom options. `union_type` and `skip` of a oneof come from here.
2. **The leading comment of each oneof**, from the source info of a file to generate. It is the doc of a oneof in the capnp and flatbuffers output.
3. **The leading comment of a file**, the one before its `syntax` statement (path 12 of the source info). It is the doc of a file.

Everything else is the IR. The request is read for two more things that are not gaps: which files to generate, and in what order the request lists them (the IR's order is not the request's, and protogen walked the request's). To see that nothing else reads a descriptor: `grep -rn "raw()\|source_code_info" crates/*/src`.

The module goes away when kiln's IR carries these; the issues are filed as the-protobuf-project/kiln#118 (oneof) and #119 (file comment), listed under [Before releasing](#before-releasing).

## How it is checked

**The baseline.** `testdata/_baseline` holds what v0.2.4 does, frozen as files: 31 cases of protos, 505 runs of them, each with its files, stderr, stdout, exit code and the `buffers.lock` it left. [`PROVENANCE`](../testdata/_baseline/PROVENANCE) says how it was made: the two Go builds, the versions of protoc, buf and kiln, and the hosts (protoc, buf, kiln, the `buffers` command and the plugin run bare). Nothing in it is edited or recorded again to make a check pass.

- `sh scripts/diff-baseline.sh BIN_DIR [CASE...]` runs every run of the cases with the binaries in BIN_DIR and compares with `expected/`: the set of files, each file below its header block, stderr, stdout, the exit code and the ledger. The only exceptions are the runs of `testdata/accepted-differences.tsv` (RUN, KIND, ROW), checked both ways: an unlisted difference fails, a listed run that no longer differs fails, and a listed run that differs in more than its KIND allows fails; accepted runs are printed and counted ([differences.md](differences.md#accepted-baseline-runs)). Exit 0: no difference, 1: a difference, 2: a wrong call. `just rust-baseline` builds the Rust binaries and runs it on `target/debug`. It needs `KILN`, protoc 37.0 and buf 1.76.0, and the `md-` runs also the recorded flatc, capnp and thrift (flatcc is optional: only flatbuffers C needs it). The `Rust baseline` workflow runs it on macOS; the job passes on the accepted list.
- `sh scripts/record-baseline.sh OLD_BIN_DIR OUT_DIR` made the recording; it refuses an `OUT_DIR` that exists.
- The graph has a baseline of its own: `testdata/_baseline/model`, one dump of the Go graph for each case, which `crates/buffers-core/tests/model_baseline.rs` rebuilds from kiln's IR and compares line by line.

**Same output, live.** `sh scripts/same-output.sh OLD_BIN_DIR NEW_BIN_DIR [PROTO_ROOT...]` runs an old and a new build on the same protos, for every target and every host that is installed, and compares as above. It proves a tree the recording has no case for. `just rust-build-old` builds v0.2.4 with Go from the tag (`scripts/release/build-old.sh` reads the tag with `git archive`, so the working tree is not touched) and `just rust-same-output` runs both. With buf it uses `strategy: all`, because buf's default makes a failing plugin run depend on timing.

The header block is the one thing not compared: the compiler line of it differs by host (see H1 in [differences.md](differences.md)).

## Before releasing

One list. Item 3 is done; the others are not.

1. **Remove the Go tree and GoReleaser**, in a commit of their own, after the decisions below: `plugin/cmd` and `plugin/factory`, `scripts/docaudit`, `.golangci.yaml`, `.github/release/goreleaser.yaml`, `release.yaml` (`release-rust.yaml` takes over the tag trigger; it runs by hand only until then), the Go jobs of `test.yaml` and `lint.yaml`, the Go recipes of `justfile` and the Go part of `scripts/audit.sh`. `go.mod` shrinks to the protobuf runtime and its header comment, which describes protokit, is rewritten; `go.sum` follows. `plugin/pb` stays, and `just rust-go-stubs` must pass before and after. Four things read the Go tree and need a decision first:
   - `plugin/factory/registry/testdata/golden` is read by `crates/protoc-gen-buffers/tests/e2e/golden.rs` and `style.rs` and by `go_goldens` in `BUILD.bazel`: keep the directory, or move it and change those three together. The goldens themselves are never rewritten.
   - `testdata/_baseline/dumper` imports `plugin/factory/source`: it needs the sources of v0.2.4 (as `build-old.sh` takes them from the tag) or a module of its own; `scripts/baseline/record-model.sh` builds it.
   - `examples/buffers.yaml` and `.gitignore` name `just langs`, and `just examples` and `just ci` have no Rust recipe yet: the README says how to render the examples with the Rust build, and what replaces these recipes is open.
   - [out-of-scope.md](out-of-scope.md) cites files of the Go tree and lines of the README by number, and the README has changed.
2. **What is left for Bazel.** Bazel has run (9.4.0 and 8.9.0; see R5 in [differences.md](differences.md)). Under Bazel, kiln-abi comes from crates.io through crate_universe at the version `Cargo.lock` pins (0.4.4), like every other crate, with no overrides (R8). Change kiln-abi only in `Cargo.toml`: `cargo update -p kiln-abi`, then `CARGO_BAZEL_REPIN=1 bazel build //...` to regenerate `Cargo.Bazel.lock`. Nothing else in `MODULE.bazel` changes. CI has no Bazel job that has run.
3. **The timing table.** Done: [timing.md](timing.md) and the timing section of the README hold the table, with the scripts, the method and the raw numbers.
4. **The decisions in [differences.md](differences.md).** Settled: E13, E14, H16, R8 and the accepted list ("done as decided on 2026-12-26" or "accepted by the maintainer, 2026-12-26"). Every other row still waits for the maintainer: accept, change or confirm gone.
5. **kiln issues.** Five are filed (the-protobuf-project/kiln#118 to #122). Each has a repro against kiln 0.4.4.
   - *ir: Oneof has no options, comment or span* (the-protobuf-project/kiln#118). `oneof shape { option (buffers.v1.oneof) = {union_type: "ShapeU"}; string circle = 6; }` under a comment, then `kiln --emit=ir-json -I . -I PROTO_ROOT .` gives `"oneofs":[{"name":"shape"}]`; the options of file, message, field, enum, enum value, service and method of the same file are there. Expected: a oneof is a node like the others.
   - *ir: File has no comment* (the-protobuf-project/kiln#119). A file whose first lines are `// Doc on syntax.` and `syntax = "proto3";` gives `{"name","span","package","syntax","json_format"}` and no comment; the comment is path 12 of protoc's source info.
   - *abi/rust: Gen::write refuses a second file of one name* (the-protobuf-project/kiln#120). Under protoc the response carries only an error, where the Go plugin handed both files back and the host decided (protoc: refused; buf: a warning, the first kept). Either document it as intended or give the plugin a way to hand both back. Until then `crates/protoc-gen-buffers/src/dupes.rs` hands both back itself (E13).
   - *ir: a proto3 field of a proto2 (closed) enum is accepted* (the-protobuf-project/kiln#121). Probe `testdata/sameoutput/open-enum-refusal`: kiln 0.4.4 compiles it and Go's descriptor check refused it (`proto3 semantics may only depend on open enums`); see E14 in [differences.md](differences.md). Until then `crates/buffers-core/src/openenum.rs` refuses the file.
   - *input: a built-in file cannot be named as an input* (the-protobuf-project/kiln#122). naming `google/protobuf/timestamp.proto` as an input gives `error[proto::input]: cannot read input: no such file or directory`; protoc accepts it. The CLI works round it in `crates/buffers/src/pipeline/builtin.rs` (C18 in [differences.md](differences.md)).
   - Already open: kiln issue 113, no windows-arm64 release. The Windows arm64 archive is built but the plugin cannot run there until kiln has one; whether the amd64 kiln runs under emulation is not tested.
6. **Version stamping.** Both binaries read `BUFFERS_VERSION` when they are built and say `dev` without it. `release-rust.yaml` sets it from the tag and checks both `--version` outputs. Nothing sets it for a Bazel build, and the Bazel source archive that `.bcr/source.template.json` names (`tpp_buffers-VERSION.tar.gz`) is not made by any workflow; `version` in `MODULE.bazel` is meant to be stamped from the tag and is not. The crates say 0.1.0 in `Cargo.toml` and are not published.
7. **The first release.** `release-rust.yaml` has never run, and none of the other new workflows has run: no CI workflow has run yet, so the CI steps added since (below) have not been seen passing. The checks workflow now runs `scripts/check-bazel-tests.sh` (every `tests/*.rs` file is a Bazel test target) and the self-test of the accepted-differences check. CI also builds flatcc 0.6.4 from its pinned source archive (the project publishes no checksum, so the sha256 was measured) and sets `FLATCC_INCLUDE`. The Homebrew cask (`scripts/release/cask.sh`, which depends on the kiln cask) was written from what GoReleaser wrote and has not been compared with it. `cargo-deny` is not pinned and the `actionlint` pin is unverified (see R4).
8. **What the README claims about languages.** The language table and the notes under it are the v0.2.4 claims. A cell-by-cell check from real compilers, with TypeScript under `tsc --strict` (not installed on the build machine; the test installs it with npm), is not done.

## Follow-ups

Not part of the release; each is to be decided on its own.

- The README's diagrams are being redrawn on another branch; two of them no longer match the measured table (the radar's FlatBuffers values, and "flatc: 15 backends" now that C comes through flatcc): to correct when that branch is merged.
- flatcc refuses five constructs the .fbs output can hold (see N1 in [differences.md](differences.md)): whether to change the emitted .fbs for them is a separate decision.
- An atomic, merged write of buffers.lock (temp file and rename; keep the entries of files the run was not given): a behaviour change, to be decided on its own. It would make strategy: all unnecessary under buf (L16 in [differences.md](differences.md)).
