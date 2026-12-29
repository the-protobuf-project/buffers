<h1 align="center">buffers</h1>

<p align="center">
  <strong>One AIP schema, every serialization surface.</strong> buffers is a
  <code>protoc</code> plugin and CLI that turns the AIP-annotated protobuf you
  already have into <strong>FlatBuffers</strong>, <strong>Cap'n Proto</strong>
  (with RPC), <strong>Apache Thrift</strong>, <strong>ROS 2</strong>,
  <strong>Square Wire</strong>, <strong>nanopb</strong> and <strong>eRPC</strong> —
  and pins every field to a target slot that does not move.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-blue.svg" alt="License: Apache 2.0"></a>
  <img src="https://img.shields.io/badge/Rust-1.89%2B-DEA584?logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/kiln-0.4.4%2B-2F6FEB" alt="kiln 0.4.4 or newer">
  <img src="https://img.shields.io/badge/AIP-clean-34A853" alt="kiln lint clean">
</p>

> [!CAUTION]
> Early development. The generated output may change between versions. Pin a
> release tag in CI, commit `buffers.lock`, and review the diff before shipping a
> regenerated schema.

<p align="center">
  <img src="docs/assets/hero.svg" alt="One .proto goes into buffers, which pins every field to a slot that does not move, and seven targets come out." width="900">
</p>

## Contents

- [Why](#why)
- [The problem it actually solves](#the-problem-it-actually-solves)
- [Install](#install)
- [Quick start](#quick-start)
- [Targets](#targets)
- [Annotations](#annotations)
- [The ordinal ledger](#the-ordinal-ledger)
- [Architecture](#architecture)
- [What it does not do](#what-it-does-not-do)
- [Performance](#performance)
- [Bazel](#bazel)
- [Development](#development)

## Why

**Most systems of any size end up speaking more than one serialization format,
and almost none of them chose to.** A service boundary is gRPC because that is
what the platform gave you. A hot path is FlatBuffers or Cap'n Proto because
parsing showed up in a profile and zero-copy was the fix. An older internal
service is Thrift because it was written before protobuf won. A mobile client
wants a small JVM runtime. A robot or a vehicle carries ROS because that is what
the hardware vendor shipped.

Each of those has its own IDL. The usual answer is to write the same types five
times and hope review catches the drift — and review does not catch it, because
the drift that matters is not a renamed field, it is a field that quietly moved
to a different slot.

buffers takes the protobuf definition as the source of truth and derives the rest.
The AIP annotations that are already there — `google.api.resource`,
`field_behavior`, `resource_reference`, the AIP-131–136 method shapes — carry
enough information to do it without a second vocabulary describing the same
things again.

Nothing here is domain-specific. It is a schema-to-schema compiler: whatever your
`.proto` describes — orders, telemetry, ledger entries, documents — is what comes
out the other side. ROS is one of seven backends, not the point of the tool.

<p align="center">
  <img src="docs/assets/pipeline.svg" alt="One .proto goes through the buffers graph, with buffers.lock holding every field's slot, into seven outputs; flatc, capnp and thrift then turn the first three into code, nanopb turns the .options into C, and erpcgen turns the .erpc into clients and servers." width="900">
</p>

One `.proto` goes through the buffers graph, with `buffers.lock` holding every field's slot, into seven outputs; `flatc`, `capnp` and `thrift` then turn the first three into code, nanopb turns the `.proto` and its `.options` into C, and `erpcgen` turns the `.erpc` into clients and servers.

## The problem it actually solves

Converting between IDLs is the easy half. The hard half is that **a field's slot
is a wire format, and the numbering schemes do not match.**

Proto field numbers are 1-based and sparse. Cap'n Proto ordinals are 0-based and
contiguous. FlatBuffers ids are 0-based, contiguous, and consumed *two at a time*
by a union. So every target needs a mapping — and a mapping recomputed from
scratch on each run silently changes when somebody deletes a field:

```proto
message Order {
  string id          = 1;   // ordinal 0
  OrderState state   = 2;   // ordinal 1
  string coupon_code = 5;   // ordinal 4   ← delete this
  double total       = 7;   // ordinal 5
}
```

Remove `coupon_code` without reserving it and `total` slides from ordinal 5 to 4.
Nothing reports it. Not protoc, not capnp, not flatc, not the consumer — which was
compiled against the old schema and now reads a `double` out of the slot that used
to hold a string.

buffers makes that visible three ways:

1. **Reserved ranges hold slots.** `reserved 5;` keeps ordinal 4 occupied, so
   nothing after it moves.
2. **An unreserved gap is a diagnostic** that names the exact line to add.
3. **`buffers.lock` records every assignment**, and `buffers verify` fails CI when
   a rebuild would move one.

```console
$ buffers verify
error: ordinal: billing.v1.Order.total: buffers.lock records ordinal 6 for
       field number 7, but this build derives 5; the ledger wins, because a
       consumer compiled against 6 is still reading it
    fix: a field was probably removed without a `reserved` declaration — add it,
         and the two will agree again
```

## Install

Both programs are written in Rust, on [kiln](https://github.com/the-protobuf-project/kiln).
**kiln 0.4.4 or newer must be installed**, on `PATH` or named by the `KILN`
environment variable. Under kiln the API graph comes with the request; under
protoc and buf the plugin starts kiln to get it, and `buffers` starts it once per
run. Without kiln the plugin stops with:

```text
this plugin reads the API graph and facts from kiln, which is not installed: install it ("brew install --cask the-protobuf-project/tap/kiln", or see https://github.com/the-protobuf-project/kiln), or set KILN to its path
```

Install the two programs any one way, and put them on your `PATH`:

```sh
# Homebrew (macOS / Linux): a cask that installs the kiln cask with it
brew install --cask the-protobuf-project/tap/buffers

# Or a release archive, with both programs in it: buffers_VERSION_OS_ARCH.tar.gz
# (.zip on Windows; linux, darwin and windows, amd64 and arm64), from
# https://github.com/the-protobuf-project/buffers/releases

# Or build them with the Rust toolchain that rust-toolchain.toml pins
git clone https://github.com/the-protobuf-project/buffers && cd buffers
cargo build --release --locked -p protoc-gen-buffers -p buffers
# target/release/protoc-gen-buffers and target/release/buffers
```

Check them with `protoc-gen-buffers --version` and `buffers --version`. A build
from source reports `dev` unless `BUFFERS_VERSION` is set when it is built. Install
kiln the way [its README](https://github.com/the-protobuf-project/kiln) says and
check `kiln --version`.

On Windows arm64 kiln 0.4.5 or newer is needed, the first with a build for it. The
Windows builds are checked by rendering the examples; the test suite does not run there.

**Go.** `go install` cannot build a Rust program. The last release that
`go install github.com/the-protobuf-project/buffers/plugin/cmd/protoc-gen-buffers`
and `.../plugin/cmd/buffers` can build is v0.2.4, and `@v0.2.4` keeps working;
from the first Rust release on, `@latest` stops with an error of Go's own. What
Go keeps is the package of the buffers.v1 option stubs, which generated Go code
imports: `github.com/the-protobuf-project/buffers/plugin/pb/bufferspbv1`. Its
import path has not changed, and it is the one Go package left here.

Emitting schema needs nothing else than kiln. Compiling that schema *into a
language* additionally needs the format's own toolchain — flatc (flatcc for C), capnp, thrift, nanopb or erpcgen —
and `buffers doctor` reports which of them you have and gives one install line for
the package manager you actually use.

## Quick start

### As a buf plugin

```yaml
# buf.gen.yaml
version: v2
plugins:
  - local: protoc-gen-buffers
    out: schema/capnp
    opt:
      - target=capnp          # flatbuffers | capnp | thrift | ros | wire | nanopb | erpc
      - lock=buffers.lock     # the ordinal ledger; commit it
      - strict=ordinal:error  # fail the build when a slot moves
```

buf's default runs one plugin process per proto directory, all on one `buffers.lock`.
The processes take turns, and each keeps the entries of the packages it was not given,
so the lock is complete either way. Up to v0.2.4 the last process won and the lock held
one directory only. Set `strategy: all` when one package is spread over several
directories, because a process replaces every entry of its own packages; it is also
faster when there are many directories:

```yaml
  - local: protoc-gen-buffers
    out: schema/capnp
    strategy: all
```

(the `opt:` list stays as above). The generated files are the same either way. A package
that was deleted leaves its entries in the lock until `buffers generate` rewrites it whole.

### With kiln

kiln runs the same plugin without buf or protoc: one `-C buffers.KEY=VALUE` for
each option, and `protoc-gen-buffers` on `PATH`. kiln also lints the protos and
prints its own warnings.

```sh
kiln -I proto --emit=buffers=schema/capnp \
  -C buffers.target=capnp -C buffers.lock=buffers.lock proto
```

### As a CLI

The CLI does strictly more: it compiles the protos itself (by running kiln), renders
every target in one pass, and runs the schema compilers afterwards.

```sh
buffers init                    # write a starter buffers.yaml
buffers generate                # render every configured target
buffers generate --lang cpp     # ... and compile the schema
buffers verify                  # CI: fail if a slot would move
buffers targets                 # what can be emitted, what is installed
```

Point it at a buf-built descriptor set whenever the protos depend on anything buf
resolves — googleapis, a BSR module — because buf has already done the resolution:

```sh
buf build proto -o descriptors.binpb --as-file-descriptor-set
```

## Targets

| Target | Emits | Toolchain | Languages |
|---|---|---|---|
| `flatbuffers` | `.fbs` | `flatc`, and `flatcc` for `c` | **c, cpp, csharp, dart, go, java, kotlin, kotlin-kmp, lobster, lua, nim, php, python, rust, swift, ts** — `c` only for the files flatcc accepts, see below |
| `capnp` | `.capnp` + RPC interfaces | `capnp` + a `capnpc-<lang>` plugin | c++, go, rust, java, kotlin, python, ts, csharp |
| `thrift` | `.thrift` + services | `thrift` | **c_glib, cl, cpp, d, dart, delphi, erl, go, gv, haxe, html, java, javame, js, json, kotlin, lua, markdown, mmd, netstd, ocaml, perl, php, py, rb, rs, st, swift, xml, xsd** — see the version note below |
| `ros` | `.msg`, `.srv`, `topics.yaml` | rosidl, via colcon | c, cpp, python |
| `wire` | `wire.gradle.kts`, `Topics.kt` | Wire, via Gradle | kotlin, java, swift |
| `nanopb` | `.options` for nanopb, beside the `.proto` | `nanopb_generator` | c |
| `erpc` | `services.erpc`, every service of the run | `erpcgen` | c, python, java |

### Calls between chips: eRPC

Give a service an id, from 1 to 255, that no other service on the link has:

```proto
import "buffers/v1/annotations.proto";

service SensorService {
  option (buffers.v1.service).erpc_id = 7;

  rpc GetReading(GetReadingRequest) returns (Reading);
}
```

Add the target to `buffers.yaml` and run `buffers generate`:

```yaml
generate:
  - target: erpc
    languages: [c, python, java]   # leave it out to get services.erpc only
```

`erpcgen` then writes a client and a server for each service. Take it from the
[releases of eRPC](https://github.com/EmbeddedRPC/erpc/releases).

> [!IMPORTANT]
> eRPC sends fields without numbers. Build both ends from the same `services.erpc`, or
> they misread each other without an error.

[examples/erpc](examples/erpc/README.md) has a server and a client you can run. Streaming
methods are left out with a warning, and Java has no `uint64` and no oneof. See
[docs/languages.md](docs/languages.md#erpc-new-since-v024) for the mapping and every limit.

### Picking a target for a language

`buffers targets` prints each target's languages for your machine, and `buffers doctor` prints what
is missing and the exact command to install it.

The language table below says, for each language, whether a target reaches it and what that takes;
a dash means it does not. `ros` and `wire` are narrow by design rather than by limitation:
each hands the schema to a build system, colcon for ros and Gradle for wire, and reaches
the languages that build system supports.

FlatBuffers reaches the most languages: it generates code for all ten below, and nine
of those are proven by a round trip. Java is the tenth: its files are generated and were
not compiled here.

Everything below was earned against this repository's own emitted schema rather
than read off a feature list. [docs/languages.md](docs/languages.md) repeats it cell
by cell, on one machine, with the current tool and with v0.2.4, and every value
there comes from a command that it names. How the cells were checked:

- **Generated** means the generator ran and wrote files; with flatc 26.12.11 `lua`
  and `nim` exit 0 and write no file for this schema.
- **Compiled** and **round trip** mean the code of the nine languages in the table
  (C, C++, Kotlin, Swift, Dart, Rust, Go, Python, TypeScript) was compiled or
  type-checked against the real runtime library, and, where the runtime has a codec,
  a message was encoded, decoded and compared. Only those cells say "yes".
  A cell that does not say yes says in a few words why, and has a caveat below. In
  every one of them v0.2.4 does the same, except where a caveat says otherwise.
- **`capnp` with Python is runtime-loaded**, so there is nothing to invoke. The
  emitted `.capnp` is loaded by pycapnp (2.3.0) and a message is written and read
  back.
- **TypeScript was typechecked, not just generated**, because producing files is
  the part that was already passing. Both toolchains write cross-file imports as
  paths, and a path is exactly what an exit code does not check: `flatc --ts` and
  `capnpc-ts` each exit 0 on output whose imports resolve to nothing. So the
  check is `tsc --strict` over every generated file with the real runtime, and for
  FlatBuffers a round trip run by node. `generated_typescript_compiles`
  (`crates/protoc-gen-buffers/tests/e2e/generated_ts.rs`) runs the first part in CI.

| Language | `flatbuffers` | `capnp` | `thrift` | `ros` | `wire` |
|---|---|---|---|---|---|
| **C** | yes, through `flatcc` (round trip), for the files it accepts; new in this version | – | generated only: `c_glib`, no runtime here | schema only | – |
| **C++** | yes (round trip) | yes, built in (round trip) | yes (compiled) | schema only | – |
| **Go** | yes (round trip) | fails: `capnpc-go` on an enums-only file (`undefined: capnp`) | yes (compiled) | – | – |
| **Rust** | yes (round trip) | yes, `capnpc-rust` (compiled) | yes, `rs` (compiled) | – | – |
| **Python** | yes (round trip) | yes, runtime-loaded (round trip) | fails: four files share one namespace, so `ttypes.py` is overwritten | schema only | – |
| **Java** | generated only | fails: `capnpc-java` aborts on the service interface | generated only | – | schema only |
| **Kotlin** | yes (round trip); `kotlin-kmp` fails | fails: the same `capnpc-java` | yes (compiled) | – | schema only |
| **Dart** | yes (round trip) | no generator exists | not run: needs pub.dev | – | – |
| **Swift** | yes (round trip) | no generator exists | no generator in thrift 0.25.0; varies by version | – | schema only |
| **TypeScript** | yes (round trip) | fails: cross-file imports (`TS2307`) | by hand only, `buffers` refuses `js:ts` | – | – |

Every cell above that does not say yes carries a caveat, and `buffers` reports
the ones it can foresee rather than letting you meet them as a crash. Each failing
cell fails the same way on the files of v0.2.4. Four values differ from v0.2.4: the C
cell, which v0.2.4 refuses; FlatBuffers Rust and Dart, which did not compile; and Thrift
C++, which did not either (the declaration order of the emitted `.thrift`). The cell by cell table is
[docs/languages.md](docs/languages.md):

- **Python needs no Cap'n Proto generator, and none exists.** pycapnp loads the
  schema when your program starts — `capnp.load("sensors/v1/sensors.capnp")` — so
  the emitted `.capnp` *is* the deliverable. `--lang python` says so and compiles
  nothing.
- **C comes from flatcc, and flatcc refuses part of what flatc takes.** flatc has
  no C generator (v0.2.4 refuses `c`), so `--lang c` (or `languages: [c]`) on the
  `flatbuffers` target runs [flatcc](https://github.com/dvidelabs/flatcc) as
  `flatcc -a -I SCHEMA_DIR -o OUT FILE...`, once per source directory, and writes the
  reader, builder and verifier headers (and flatcc's common headers) into the
  language's output directory, in a subdirectory per source directory. Install it
  with `brew install flatcc`; elsewhere build it from source with CMake. The emitted
  `.fbs` files are not changed for it: flatcc runs in a temporary copy that adds the
  one declaration it lacks (`attribute "shared";`), and the copy is removed
  afterwards. The five examples all compile this way: every header passes
  `cc -std=c11 -fsyntax-only`, and a program linked with `libflatccrt.a` builds a
  `Reading` of `sensors.fbs`, verifies it and reads it back. Five constructs flatcc
  0.6.4 still refuses, and
  `buffers` does not work around them: an enum with no zero value, two types of one
  name, a dotted type name, a vector of vectors, and a reference to a type no schema
  declares (`google.protobuf.SourceContext`). Then `buffers` exits 1 with the file,
  the construct, flatcc's own line and the word flatcc. Of 133 emitted `.fbs` files
  checked by hand, 108 are accepted. flatcc is optional in `buffers doctor`, which
  counts it for `--strict` only when `buffers.yaml` asks for `c`. The plugin never
  starts it. See [docs/languages.md](docs/languages.md).
- **C for a microcontroller comes from the `nanopb` target**, which is not in the table
  because it has one language. [nanopb](https://jpa.kapsi.fi/nanopb/) reads the `.proto`
  itself and needs to know how large each string, bytes field and list may get.
  `buffers` writes that `.options` file from `(buffers.v1.field).max_len` and
  `fixed_len`, and with `languages: [c]` runs `nanopb_generator`. A field without a
  bound becomes a callback in nanopb; `buffers` warns, names the field and never makes
  up a bound. A list of strings always is one, because one number cannot give both
  the count and the size. A test compiles the C, and decodes and encodes a message with
  the same bytes as protoc. Install it with `brew install nanopb` or, in a Python
  virtual environment, `pip install nanopb`. The mapping is in
  [docs/languages.md](docs/languages.md#nanopb-new-since-v024).
- **Calls between chips come from the `erpc` target.**
  [eRPC](https://github.com/EmbeddedRPC/erpc) carries a call over UART, SPI, shared
  memory or TCP, without HTTP. The target writes your services in eRPC's own language,
  and with `languages: [c, python, java]` runs `erpcgen`, which writes the client and
  the server. Each service needs an id: `option (buffers.v1.service).erpc_id = 7;`.
  eRPC sends fields without numbers, so build both ends from the same file. Tests call
  between C and Python both ways, and from Java to Python, over TCP. The mapping and
  the limits are in [docs/languages.md](docs/languages.md#erpc-new-since-v024).
- **FlatBuffers Rust is one module tree.** `buffers` runs flatc once over all the
  schemas and gets a `mod.rs` and one file per type (`sensors/v_1/sensor_generated.rs`);
  add the directory to your crate as a module. v0.2.4 wrote one file per schema, which
  did not compile (`E0425: cannot find type`); delete those files when you upgrade.
  flatc's Rust still fails for a message named `A` and for some namespaces that repeat
  a part of their own name. [docs/languages.md](docs/languages.md)
- **FlatBuffers Dart gets its imports corrected.** flatc writes imports between
  directories that point at no file, so `buffers` rewrites those lines; the files keep
  their names and places. A field whose name starts with `_` still fails.
  [docs/languages.md](docs/languages.md)
- **FlatBuffers Kotlin-KMP does not compile:** `unresolved reference 'Sensor'`, and 15
  of the 23 files flatc writes hold only the header. FlatBuffers Kotlin (the JVM one) round-trips. v0.2.4 is the
  same. [docs/languages.md](docs/languages.md)
- **Cap'n Proto Go fails on this schema.** `capnpc-go` writes `capnp.EnumList`
  without the import into a file that holds only enums; `buffers` warns first. v0.2.4
  is the same. [docs/languages.md](docs/languages.md)
- **Thrift Python overwrites its own types.** The four schema files share the
  namespace `sensors.v1`, so thrift writes one `ttypes.py` for all of them, and
  importing it fails. v0.2.4 is the same. [docs/languages.md](docs/languages.md)
- **Thrift Dart needs pub.dev.** Its runtime depends on `fixnum`, `http` and
  `logging`, so the check was not run. [docs/languages.md](docs/languages.md)
- **Thrift C++ now compiles.** The approved declaration order puts a struct before
  the structs that hold it. With v0.2.4 `clang++` stopped at
  `field has incomplete type 'PointCloud'`. [docs/languages.md](docs/languages.md)
- **`ros` and `wire` are schema only.** The consuming build (colcon, Gradle) runs
  the code generator, so nothing was compiled here.
- **Thrift's generator set moves between releases.** Thrift 0.24 dropped the
  Swift generator and added Mermaid; the thrift Ubuntu currently packages is the
  other way round. Both are ordinary supported versions, so the language column
  above is a **superset** rather than a description of any one build. `buffers`
  asks the installed compiler what it actually has, and a language it lacks is
  reported with the set it does offer rather than as thrift's bare
  `Unable to get a generator`. Thrift 0.25.0, the one checked, has no Swift.
- **Java and Kotlin cannot carry the RPC interfaces.** capnproto-java is
  serialization-only and its plugin aborts on an interface with
  `failed: interfaces not implemented`, naming a line in its own C++. The build
  warns first, names the service, and points at
  `(buffers.v1.service).targets` — messages generate fine without it, a path that
  was not run here, so those two cells fail. v0.2.4 is the same. Kotlin is
  the same path, since Cap'n Proto has no Kotlin generator and Kotlin consumes
  the Java output over JVM interop. [docs/languages.md](docs/languages.md)
- **Cap'n Proto TypeScript resolves only from one directory.** Both generators —
  `capnpc-ts` and the maintained `capnp-es` fork — turn a Cap'n Proto import into
  a TypeScript one by making the schema's own path relative, and that path is
  relative to the *schema root* while capnp writes the file into the mirrored
  tree. The two coincide only at the root, so `sensors/v1/sensors.capnp`
  importing `/buffers/wellknown.capnp` emits
  `import { Timestamp } from "./buffers/wellknown.capnp.js"` into a file at
  `sensors/v1/`, and `tsc` reports `TS2307: Cannot find module` (confirmed on both
  generators). The generator
  exits 0 either way, so `buffers` warns before it runs. Nothing in the schema
  can correct it: capnp picks the output path and the generator picks the import
  text, and neither sees the other. Take TypeScript from the FlatBuffers target,
  whose `--ts` output resolves across a nested tree. v0.2.4 is the same.
  [docs/languages.md](docs/languages.md)

The absent generators are upstream facts, not omissions here.
[Cap'n Proto's own list of implementations](https://capnproto.org/otherlang.html)
names no Swift, Dart or Kotlin implementation; the only `capnpc-swift` is an
[abandoned work in progress](https://github.com/Danappelxx/capnpc-swift). And
Thrift ships no Swift generator in 0.24 whatever its documentation suggests — the
language list above is transcribed from `thrift --help` and checked against the
installed binary by a test, because the first version of it was written from docs
and claimed two generators that do not exist while omitting one that does.

Wider than the table: `thrift` is the only target reaching Erlang, OCaml, Perl,
Ruby, D, Haxe or Common Lisp; `flatbuffers` is the only one reaching Nim or
Lobster; both reach C#, PHP and Lua, except that FlatBuffers' Lua writes no file with flatc 26.12.11.

TypeScript is spelled `ts`: `buffers` refuses `typescript` on FlatBuffers, and `ts` and
`js:ts` on Thrift, each with the list of spellings it accepts. The FlatBuffers one
is the whole story — `flatc --ts` writes the namespace tree itself, so the output
lands beside your other generated code and cross-namespace imports resolve
against the output root. Thrift's is an option on its JavaScript backend rather
than a generator of its own: `--gen js:ts` writes `.d.ts` declarations alongside
the `.js`, services included. `buffers generate --lang js:ts` does not reach it,
because the language is a generator name and `js:ts` is a generator with an
option; run `thrift --gen js:ts` on the emitted `.thrift` yourself. Naming `ts` as a
thrift language does not reach it either, because thrift has no generator by that name.

FlatBuffers and Thrift are the two broad ones. Every entry in the FlatBuffers row
but `lua` and `nim` was verified by running `flatc` against this repository's own
emitted schema (those two write no file with flatc 26.12.11);
every entry in the Thrift row is a generator built into the one `thrift` binary,
so unlike Cap'n Proto there is nothing extra to install per language.

How far one `.proto` reaches, by backend count:

| Target | Backends |
|---|---|
| `thrift` | 30 |
| `flatbuffers` | 16 |
| `capnp` | 8 |
| `ros` | 3 |
| `wire` | 3 |
| `erpc` | 3 |
| `nanopb` | 1 |

The numbers are generator backends, as `buffers targets` counts them, not a quality
ranking, and Thrift's is the superset across versions rather than any one build.
Seven of its 30 emit documentation or a schema description rather than a
language — GraphViz, HTML, Markdown, Mermaid, JSON, XML and XSD;
Cap'n Proto's eight are the ones that vary: C++ is built into `capnp` itself and
Python needs no generator at all, while the other six are separately installed
`capnpc-` plugins — five binaries, since Kotlin is served by `capnpc-java`.
Thrift's are all built into the one binary, and so are FlatBuffers' except C, which needs `flatcc`. Reach is one axis —
what each format can actually *hold* is the next section, and it runs the other
way.

Cap'n Proto ships **only** its C++ generator; every other language is a separate
`capnpc-<lang>` binary you install. `buffers` checks for it before invoking capnp
and reports the install line rather than letting capnp fail with a bare exec
error.

### Getting the compilers

No compiler is needed to emit schema — `.fbs`, `.capnp`, `.thrift` and `.msg` are
written by `buffers` itself. They are needed only when a run asks for a language,
and `buffers doctor` reports which are present and gives one install line, chosen
for the package manager you actually have:

```console
$ buffers doctor
platform: linux/amd64   package manager: apt

TARGET       COMPILER  STATUS
flatbuffers  flatc     ok — flatc version 25.2.10
capnp        capnp     ok — Cap'n Proto version 1.0.2
thrift       thrift    NOT INSTALLED
ros          —         driven by colcon in the consuming build
wire         —         driven by Gradle in the consuming build

thrift (thrift):
  install: sudo apt-get install -y thrift-compiler

FLATBUFFERS LANGUAGE  COMPILER  STATUS
c                     flatcc    NOT INSTALLED (optional)

flatbuffers/c (flatcc):
  install: see https://github.com/dvidelabs/flatcc
           Without Homebrew, build it from source with CMake.

flatcc is optional: only flatbuffers C needs it, and buffers.yaml asks for none.

NANOPB LANGUAGE  COMPILER          STATUS
c                nanopb_generator  NOT INSTALLED (optional)

nanopb/c (nanopb_generator):
  install: see https://jpa.kapsi.fi/nanopb/
           Without Homebrew, in a Python virtual environment: pip install nanopb.

nanopb is optional: only the nanopb target needs it, and buffers.yaml asks it for no C.

ERPC LANGUAGE    COMPILER  STATUS
c, python, java  erpcgen   NOT INSTALLED (optional)

erpc (erpcgen):
  install: see https://github.com/EmbeddedRPC/erpc/releases
           Take erpcgen from the zip for this system and put it on PATH.
           The erpc of Homebrew is another program. PyPI's erpc is the Python runtime, without erpcgen.

erpcgen is optional: only the erpc target needs it, and buffers.yaml asks it for no language.
```

`buffers doctor --strict` exits non-zero when anything is missing, for a CI
preflight. flatcc counts as missing only when the `buffers.yaml` in the working
directory asks for language `c` on the `flatbuffers` target, nanopb only when it asks for
`c` on the `nanopb` target, and erpcgen only when it asks the `erpc` target for a language.

> **Why the compilers are not bundled into the binary.** flatc, capnp and thrift
> are all C++ programs — thrift's is a bison grammar over some fifty thousand
> lines — and a Rust binary does not contain them. The two ways round it are
> both worse than a one-line install: vendoring the sources behind a build script
> would require a C++ toolchain to build `buffers` at all and end the static,
> cross-compiled release builds, and embedding prebuilt binaries would mean
> shipping three compilers × every supported platform inside every release, then
> keeping each one patched. So `buffers` shells out, and puts the effort into
> making a missing compiler report itself precisely rather than as an exec error.

### Output layout

Generated language code is laid out the way protoc lays out its own: paths
mirroring the proto source tree, and packages taken from the proto's own
`java_package` / `go_package` rather than the bare proto package.

One `proto/billing/v1/billing.proto` becomes:

```text
generated/
├── cpp/
│   └── billing/
│       └── v1/
│           └── billing_generated.h
├── go/
│   └── billingv1/
│       └── order.go
├── java/
│   └── com/
│       └── billing/
│           └── v1/
│               └── Order.java
├── python/
│   └── billing/
│       └── v1/
│           └── Order.py
└── ts/
    └── billing/
        ├── v1.ts
        └── v1/
            └── order.ts
```

The three that declare a package declare the one the proto asked for —
`billing::v1` for C++, `billingv1` for Go, `com.billing.v1` for Java — rather
than the bare proto package each generator would have derived on its own.

That takes per-directory invocation, because flatc is really two behaviours: Go,
Java, Kotlin and Python build a tree from the schema namespace, while C++, Rust,
Swift and Dart emit one flat file per schema with the namespace inside the file.
Left alone, the second group drops every schema in a tree into a single directory,
where same-named files collide. `buffers` compiles those per source directory and
passes `--keep-prefix` so the generated `#include`s still resolve across the
result — a tree that looks right but does not build is the failure mode here, and
there is a test that compiles it.

**The directory is the proto package, not the proto file.** This is the part that
surprises people reading the output for the first time, and it is worth being
explicit about because nothing in the tree hints at it. Every `.proto` in one
package generates into one directory, so four source files —
`sensors.proto`, `enums.proto`, `geometry.proto`, `sensors_service.proto`, all
declaring `package sensors.v1` — produce a single `sensors/v1/` holding every type
from all four, side by side. There is no `sensors/` and `enums/` beneath it. That
matches protoc, whose Go and Java output is likewise addressed by package rather
than by file. The ordinal ledger takes the same view: it identifies a message as
`sensors.v1.CreateSensorRequest`, package-qualified with no file component, so
moving a message between files in one package is not a change it records. Which
file a message was written in is an authoring detail consumers never see.

TypeScript shows this most plainly, because flatc writes one file per *type*
rather than per schema:

```
ts/
  sensors/
    v1.ts                       <- barrel: re-exports the whole package
    v1/
      sensor.ts                 <- from sensors.proto
      reading.ts                <- from sensors.proto
      sensor-kind.ts            <- from enums.proto
      health-state.ts           <- from enums.proto
      pose.ts                   <- from geometry.proto
      vector3.ts                <- from geometry.proto
      get-sensor-request.ts     <- from sensors_service.proto
      ...
  buffers/
    wellknown.ts
    wellknown/
      timestamp.ts
```

Twenty-odd files in `sensors/v1/` is the expected shape, not a missing grouping.
Import the barrel — `import { Sensor, Pose } from './sensors/v1.js'` — and the
per-type files stop mattering; they exist because flatc emits them that way, and
the names are kebab-cased from the type, so `CreateSensorRequest` becomes
`create-sensor-request.ts`. The cross-package import in `reading.ts` reaching
`'../../buffers/wellknown/timestamp.js'` is the reason the layout has to be exactly
this: those paths are written by flatc against the output root, so moving the tree
breaks them. See `crates/buffers-langs/src/layout.rs`.

**Go file names are snake_case.** flatc writes one file per generated *type*, in
PascalCase — `Order.go`, `CreateOrderRequest.go` — where Go uses lowercase
snake_case. `buffers` renames them afterwards, so you get `order.go` and
`create_order_request.go`.

The rename is safe because **a Go file name means nothing to the compiler**: the
package is declared inside the file and the type names are untouched, so
`Order.go` and `order.go` build identically. That is a Go-specific property, and
the rename is applied to Go alone — `Order.java` *must* contain `class Order`.

The one thing a Go file name does mean is a build constraint, which makes the
naive version of this actively dangerous:

| type | naive rename | effect |
|---|---|---|
| `OrderTest` | `order_test.go` | becomes a test file, excluded from the package |
| `OrderLinux` | `order_linux.go` | compiled only on Linux |
| `OrderAmd64` | `order_amd64.go` | compiled only on amd64 |

Each silently drops a type, with no error until something references it. A guard
word is appended in those cases (`order_test_fbs.go`), using kiln-abi's
`naming::go_file`, which knows the constrained suffixes.

flatc's own `--gen-onefile` would give idiomatic names directly and is not used:
the Go it emits does not compile, because every file gets a fixed
`flatbuffers` + `strconv` import block regardless of content, so any schema
without tables or without enums fails on an unused import.

Two limits worth knowing, both flatc's:

- **Kotlin ignores the package option.** `--java-package-prefix` is Java-only, so
  Kotlin output declares the bare namespace and will not share a package with the
  Java output from the same schema. `buffers` warns rather than passing a flag
  that silently does nothing.
- **Go needs `go_module`.** flatc writes cross-package imports as bare namespace
  paths (`import "buffers/wellknown"`), which resolve against no module. Set
  `go_module` per generate entry — each target's Go output lives in its own
  directory, so one value cannot describe both.
- **`java_package` must end with the proto package.** flatc offers a prefix
  prepended to the namespace, not a package to set, so `com.billing.v1` over
  `billing.v1` works and `com.example.api` cannot be expressed. That is warned
  about too.

> **Why not emit into the same directory as your protobuf code?** Because they
> collide. `protoc-gen-go` and `flatc` both declare `type Order struct` in
> package `billingv1`, so the two cannot share a Go package — nor a Java package,
> nor a C++ namespace. Mirroring the tree gets the ergonomics without the
> collision: the output sits beside your protobuf output, one directory per
> encoding.

> **Cap'n Proto + Go** needs two things the schema does not otherwise carry.
> `capnpc-go` rejects any file without a `$Go.package` annotation, and its
> `$Go.import` must name where the generated file lands — which is the *schema*
> path under a module root, not what `option go_package` describes. Set
> `go_module` (the CLI config or the `go_module=` plugin opt) and both are emitted
> for you. A file declaring **only enums** additionally hits an upstream
> `capnpc-go` defect — it emits `capnp.EnumList` without importing `capnp` — which
> `buffers` warns about rather than letting you meet it as `undefined: capnp` in
> generated code.

### What each target has to decide

**FlatBuffers.** Every field gets an explicit `id:`, so the vtable layout is a
property of the schema rather than of declaration order. A union consumes *two*
ids — flatc synthesizes a hidden discriminant — and getting that wrong shifts
every later field by one. Maps become vectors of `(key)`-marked entry tables,
which preserves the lookup and not just the data. Oneofs become unions, with a
wrapper table per non-table arm since FlatBuffers unions may only hold tables.

**Cap'n Proto.** The closest fit: a proto oneof *is* a capnp union, and all six
integer widths exist. Identifiers are rewritten because capnp's grammar requires
a lowercase initial on members — `display_name` becomes `displayName`, exactly as
protojson already does. Every declaration carries a derived 64-bit ID so
regenerating an unchanged proto is byte-identical. Server-streaming methods become
a caller-supplied sink capability, which is the idiom, since capnp RPC has no
streaming return.

**Apache Thrift.** The one target where the slot mapping is the identity. A
Thrift field id is 1-based, sparse and permanent — which is exactly a proto field
number — so this target emits the proto number verbatim and **`buffers.lock` has
no authority over its output**. Deleting a field without reserving it cannot shift
anything here, because nothing slides down to fill the gap. Identifiers are left
alone for the same reason Cap'n Proto's are rewritten: Thrift's grammar demands no
case, so `display_name` stays `display_name` and `ORDER_STATE_SHIPPED` stays
itself.

It also has the only real `map<K,V>` of the five, so a proto map stays a map
rather than decaying into a list of pairs, and a oneof becomes a real `union`.

What it gives up: no unsigned integers (a `uint64` keeps its 64 bits and reads
back negative above the signed maximum — reported per field), no 32-bit float, no
streaming, and no nesting. Two further things are decided rather than derived.

**`required` is never emitted.** Thrift's `required` is a permanent wire contract
— a reader rejects any message lacking the field, forever — while AIP-203
REQUIRED is an API rule services relax routinely. Rendering one as the other would
freeze a decision the proto did not make, in a format where it cannot be unfrozen.

**A field number above 32767 is dropped, loudly.** This is the one place the
identity mapping breaks: a Thrift field id is a signed 16-bit integer, and a proto
field number runs to 536870911. Thrift does not refuse the overflow — it warns,
exits zero, and truncates the id into sixteen bits, which silently puts two fields
in one slot. buffers omits the field and reports it instead, because a schema
missing a field it names is recoverable and a schema writing two fields to one id
is not.

**ROS 2.** The lossiest, and the target that says so loudest. No enums (they
become constant-carrying messages), no unions (a oneof becomes a discriminant
constant block plus fields, and the build warns that nothing enforces it), no
maps, no optionals. What ROS has that nothing else here does is a **bound in the
type**: `float64[<=64]` is not `float64[]`, which is what
`(buffers.v1.field).max_len` exists for.

**Square Wire.** Emits no schema at all — Wire consumes `.proto` directly, so
copying it would only create a second copy to drift. What it emits is the wiring
Wire needs and proto does not supply: **tree-shaking roots derived from AIP**.
An API's reachable surface is exactly its services plus its resources, so the
roots list writes itself, with the justification on every line.

**nanopb.** Emits no schema either: nanopb reads the `.proto` and keeps its field
numbers, so this target takes nothing from the ledger. What a `.proto` cannot say is
how much memory a field needs, and a microcontroller has to know that before it
starts. `max_len` and `fixed_len` say it, and the target writes them the way nanopb
reads them.

**eRPC.** The other targets with services describe a call and leave the transport to a
large library. eRPC is small enough for a microcontroller, and pays for it: no field
numbers, no streams, one byte for the id of a service and one for that of a method. The
id of a method is its slot in the ledger, plus one. The id of a service is yours to
choose, because no hash fits one byte without two services meeting in it one day.

## Annotations

`buffers.v1` shapes how a proto lands in each target. It deliberately says nothing
about what anything is *called* — for a serialization schema the proto field name
is not a policy, it is the mapping.

```proto
import "buffers/v1/annotations.proto";

option (buffers.v1.file) = {
  namespace: "billing.v1"
  jvm_package: "com.billing.v1"
  file_id: "BILL"          // FlatBuffers file_identifier
};

message LatLng {
  option (buffers.v1.message) = {layout: LAYOUT_STRUCT};  // packed, not evolvable

  double latitude = 1;
  double longitude = 2;
}

enum OrderState {
  option (buffers.v1.enumeration) = {underlying: INT_WIDTH_UINT8};  // one byte, not four
  ORDER_STATE_UNSPECIFIED = 0;
  ORDER_STATE_SHIPPED = 1;
}

message Order {
  reserved 6;  // holds the slot of a removed field — see below

  string currency_code = 5 [(buffers.v1.field) = {max_len: 3}];  // ISO 4217; ROS: string<=3
}
```

| Option | Applies to | What it decides |
|---|---|---|
| `namespace`, `ros_package`, `jvm_package` | file | per-target package names |
| `file_id`, `file_extension` | file | FlatBuffers `file_identifier` / `file_extension` |
| `capnp_id` | file, message, service | pins a Cap'n Proto ID when adopting an existing schema |
| `erpc_id` | service | the eRPC id, 1 to 255; the `erpc` target needs one for each service |
| `layout` | message | `LAYOUT_STRUCT` for a packed, fixed-size record |
| `fbs_root` | message | the FlatBuffers `root_type` |
| `ordinal` | field, enum value, method | pins a slot — for adoption only |
| `max_len`, `fixed_len` | field | ROS array and string bounds |
| `key`, `shared` | field | FlatBuffers `(key)` / `(shared)` |
| `capnp_group` | field | folds fields into a Cap'n Proto `group` |
| `underlying`, `bit_flags` | enum | FlatBuffers underlying width / bitmask |
| `transport`, `topic` | method | ROS service vs topic vs action |
| `skip`, `targets` | most | exclude, or restrict to named targets |

`LAYOUT_STRUCT` is **opt-in, never inferred.** A message of two doubles is
struct-eligible, and adding a string to it is an ordinary wire-compatible proto
change — but it would flip the message from packed to vtable-backed, which *is*
breaking in FlatBuffers. Packing trades evolution for density, so it is opted into
rather than fallen into.

## The ordinal ledger

`buffers.lock` records the slot every field was assigned, keyed by proto field
number.

Keyed by **number**, not name: renaming a proto field is not a wire change, and a
ledger keyed by name would read a rename as a delete-plus-add and hand the field a
fresh ordinal — inventing a breaking change out of a compatible one.

```yaml
messages:
  - message: billing.v1.Order
    fields:
      - number: 1
        ordinal: 0
        name: id
      - number: 7
        ordinal: 6
        name: total      # 5 is held by `reserved 6;`
```

Commit it. Run `buffers verify` in CI. `.gitattributes` marks it `-merge`, because
a conflict here is a real conflict about wire compatibility and resolving it
textually would let git pick a winner.

Precedence when the three sources disagree:

<p align="center">
  <img src="docs/assets/slot-precedence.svg" alt="A field takes its pinned ordinal if it has one, else the slot recorded in buffers.lock, else a slot derived from its proto field number." width="526">
</p>

A pin, the explicit `(buffers.v1.field).ordinal` option, outranks the ledger — it is the escape hatch for adopting a `.capnp` that
predates this plugin — but a pin that contradicts the ledger is *reported*,
because noticing a slot moving is the ledger's entire job.

**Thrift is exempt, and the exemption is worth understanding.** The ledger exists
because Cap'n Proto ordinals and FlatBuffers ids are 0-based and contiguous, so a
deleted field drags everything after it down one. Thrift ids are 1-based, sparse
and permanent — the same scheme proto uses — so `buffers` emits the proto field
number unchanged and nothing can shift. `buffers.lock` still records the ordinals
the other targets are rendered from; it simply has no say over a `.thrift`, which
is why those files' banners do not send you to it.

## Architecture

Built on [kiln](https://github.com/the-protobuf-project/kiln) through kiln-abi, the
contract between kiln and its plugins. Up to v0.2.4 it was built on
[protokit](https://github.com/the-protobuf-project/protokit), the IR engine
behind [store](https://github.com/the-protobuf-project/store) and
[cache](https://github.com/the-protobuf-project/cache);
[docs/on-kiln.md](docs/on-kiln.md) says which module replaced which part of it.

```text
buffers/
├── protobuf/
│   └── buffers/
│       └── v1/
│           ├── annotations.proto
│           ├── rpc.proto
│           └── schema.proto
├── crates/
│   ├── protoc-gen-buffers/
│   ├── buffers/
│   ├── buffers-langs/
│   └── buffers-core/
│       ├── options/
│       ├── pb/
│       ├── graph/
│       ├── ledger/
│       ├── diag/
│       └── targets/
│           ├── flatbuffers/
│           ├── capnp/
│           ├── thrift/
│           ├── ros/
│           ├── wire/
│           ├── nanopb/
│           └── erpc/
└── plugin/
    └── pb/
        └── bufferspbv1/
```

`protobuf/buffers/v1` is the vocabulary, published as a BSR module. `crates/`
holds the two entry points, `protoc-gen-buffers` and `buffers`, and the two
libraries they share. `plugin/pb/bufferspbv1` is the one Go package left: the
generated Go stubs of the vocabulary, which Go users import. How a run moves
through it:

<p align="center">
  <img src="docs/assets/architecture.svg" alt="The protoc plugin and the CLI both read the request through kiln; buffers-core turns that graph into the seven targets, and only flatbuffers, capnp, thrift, nanopb and erpc go on to buffers-langs." width="900">
</p>

`protoc-gen-buffers` is the protoc plugin and `buffers` is the CLI; both read the request through kiln, and only `flatbuffers`, `capnp`, `thrift`, `nanopb` and `erpc` go on to `buffers-langs` and a compiler.

`buffers-core::targets` is the one place that names the targets: a `Target`
with one `render` from a request to the files and the diagnostics. The golden
tests live in `crates/protoc-gen-buffers/tests/e2e`, and `kiln plugin test` runs
the cases under `crates/protoc-gen-buffers/testdata`.

**Why its own message graph, and not protokit's other two.** Until v0.2.4 the
message graph this plugin renders from lived in protokit as `protokit/buffers`,
alongside the schema IR and the service IR. It was a third frontend rather than a
use of either, because both fail for a serialization target in ways configuration
cannot fix. The schema IR folds messages into databases and tables — right for a
generator that stores things, wrong here: it keeps only resources and what is
reachable from them, so a plain value type like `Money` or `LatLng` has no
representation, while a `.fbs` that omits it does not compile. It also collapses
the four 64-bit widths into one neutral type, which a database is right to do and
a serialization schema is not. The service IR is closer, but only materializes
messages reachable from a method — and a `.proto` of pure messages with no service
is the most common input a serialization plugin gets. A schema that disappears
when you delete the service is not a schema. The graph is still a model of its
own, now built by `graph` from kiln's IR, which lists every message of every file.

What stays in this repository is the vocabulary: `buffers.v1`. kiln's IR carries
the options of a node as bytes, and `options` decodes the extensions 53000 to
53007 into plain values, through prost types written by hand in `pb` and checked
against the protos by `scripts/check-pb.sh`. The IR does not carry the options and
the comment of a oneof, nor the comment of a file; those are read from the
request's descriptors in one module, `graph/oneof_gap.rs`, which goes away when
kiln's IR has them.

What kiln-abi supplies beyond the IR: the plugin contract (reading the request,
writing the response, finding kiln under protoc and buf), the reproducible banner
(`kiln_abi::header`) and the naming helpers (`kiln_abi::naming`). There is no
template engine: a target writes into a string with `write!`.

## What it does not do

**The plugin never starts a schema compiler.** `protoc-gen-buffers` emits schema
and stops. Running flatc from inside a protoc plugin would hand that compiler's
availability, exit codes and latency to everyone who only wanted a descriptor pass.
Everything needing a subprocess lives in the CLI. The one program the plugin may
start is kiln, under protoc and buf, to read the API graph; it is a dependency of
the plugin's input, not a tool that runs on its output, and `buffers-langs`, which
drives flatc, capnp, thrift, nanopb and erpcgen, is a crate the plugin does not depend on.

**`option go_package` is not required.** protogen — the library every Go protoc
plugin builds on, and the one v0.2.4 was built with — refused a request whose
generated files declare no Go import path. That is right for `protoc-gen-go` and
wrong here: a `.proto` that will only ever be compiled to FlatBuffers or Thrift has
no reason to name a Go package. `buffers` supplies one out of band so the request
builds, while leaving the descriptor untouched, so the Cap'n Proto target still
knows the option is absent and says so rather than inventing a `$Go.package`.
The Rust plugin has no protogen, and keeps its rules for the Go import path and
their sentences as v0.2.4 had them (`crates/protoc-gen-buffers/src/gopkg.rs`).

**It does not rename anything.** Other protokit plugins read `entity.v1` so two
generators agree on what a table is *called*. buffers does not, because for a
serialization schema the proto name is not a naming policy — it is the mapping,
and renaming a field on its way into a `.capnp` would break the correspondence
between what a producer writes and what a consumer reads.

**eCAL is not wired yet.** The ROS target already emits `topics.yaml` — the
topic-to-message binding that exists nowhere in any IDL — which is what eCAL
publisher and subscriber generation will read. An eCAL channel and a ROS topic are
the same idea under two names.

## Performance

How long the plugin takes was measured against the Go plugin it replaces
(v0.2.4), on two cases: the repository's `examples/proto` (4 files, 16 messages,
451 lines) and a generated tree (24 files, 960 top-level messages, 30639 lines).
Both plugins were run under `kiln`, `buf` and `protoc`, for the five targets of v0.2.4, on
2026-12-26 on an Apple silicon laptop with 14 cores and 36 GB of memory, that was
not idle. Each cell is the median of 11 runs in milliseconds, old and new
alternating cell by cell, with the minimum and maximum of every cell in the raw
numbers. "Cold" means the plugin's cache of kiln's answer was empty; "warm"
means an earlier run had filled it. The table shows the flatbuffers target.

| Case | Host | Old (Go) | New cold | New warm |
| --- | --- | --- | --- | --- |
| examples | kiln | 48.0 (38.1-176.6) | 34.9 (34.3-373.8) |  |
| examples | buf | 41.5 (40.6-225.3) | 63.4 (62.0-68.8) | 46.5 (37.8-77.7) |
| examples | protoc | 91.2 (89.6-112.0) | 112.3 (111.1-126.8) | 89.0 (87.9-92.9) |
| large | kiln | 758.0 (716.8-9708.5) | 793.9 (732.6-932.6) |  |
| large | buf | 307.4 (296.1-409.4) | 780.9 (726.0-6228.2) | 408.2 (337.0-655.7) |
| large | protoc | 473.7 (451.9-767.5) | 800.3 (777.7-1854.3) | 465.0 (454.4-494.7) |

Under `kiln` the new plugin is level with the old one (large: 793.9 against
758.0 ms, within the spread), under `protoc` it is level when warm (large: 465.0
against 473.7 ms) and slower when cold (800.3), and under `buf` it is slower both
ways (large: 780.9 cold and 408.2 warm against 307.4); in these runs it was not
clearly faster in any cell. The `buf` rows are from before the plugin processes took
turns on `buffers.lock`; with that, large under `buf` is 866.9 cold and 538.5 warm
against 306.7, and `strategy: all` brings it down. All cells, the spread, the load readings and the
method are in [docs/timing.md](docs/timing.md).

## Bazel

The repository is a Bazel module, `tpp_buffers`, for Bazel 8.x and 9.x:

```starlark
bazel_dep(name = "tpp_buffers", version = "X.Y.Z")
```

`@tpp_buffers//crates/protoc-gen-buffers` and `@tpp_buffers//crates/buffers` are the
two programs, and `@tpp_buffers//:buffers_v1_proto` is the `proto_library` of the
vocabulary, for your own protos to depend on. `buffers_generate`, from
`@tpp_buffers//bazel:defs.bzl`, runs the plugin under kiln on a `proto_library` for
one target and writes that target's files and its `buffers.lock` into a directory.
kiln is not in the Bazel Central Registry: `@tpp_buffers//bazel:kiln.bzl` fetches
the pinned release binaries and `kiln_binary` picks the one of the platform
(there is none for Windows). `e2e/` is a module that uses all of this as you would.

> [!NOTE]
> Bazel builds every crate, kiln-abi included, from crates.io at the versions in `Cargo.lock`. rules_rust is 0.75.0, so Bazel 8.x and 9.x both work.
>
> `bazel test //...` passes with Bazel 9.4.0 and 8.9.0, in the root and in `e2e/`. Tests that
> drive the machine's compilers skip those parts in the sandbox; `bazel test --config=toolchains //...`
> gives them the machine's `PATH` and makes a missing compiler an error. What is left for
> Bazel is in [docs/on-kiln.md](docs/on-kiln.md#before-releasing).

## Development

The example protos under `examples/proto` model a sensor API, and `examples/generated`
has what each target writes for them, except `erpc`, which has an example of its own,
with a server and a client: [examples/erpc](examples/erpc/README.md). That is a fixture
choice, not a statement about scope: it exercises bounded arrays, a oneof, a map,
a streaming method and a packed struct in one tree, which is most of the hard
cases in one place. Nothing in the plugin knows what a sensor is.

```sh
just ci                 # most of what CI checks, in one go
just examples           # render the example protos into examples/generated
just rust-lint          # rustfmt, clippy with warnings as errors, cargo deny
just rust-test          # unit + golden + toolchain tests; a missing compiler skips its test
just rust-test-strict   # the same, and a missing compiler (flatc, capnp, thrift, go, npm) fails
just rust-plugin-test   # kiln plugin test of crates/protoc-gen-buffers (needs kiln)
just rust-aip           # kiln -D warnings over every proto here; zero findings, no suppressions
just rust-audit         # every file under 200 lines, every public item documented, no unsafe, no unwrap
just rust-baseline      # the Rust binaries against the recorded output of v0.2.4
just rust-same-output   # old and new binaries on the same protos, side by side
```

`just --list` shows the rest. The recipes that run kiln want kiln 0.4.4 on
`PATH` or named by `KILN`. The Rust toolchain is the one in `rust-toolchain.toml`.

The test suite makes three separate claims. The **golden tests** assert the output
has not changed. The **toolchain tests** assert it is valid — running the real
`flatc`, `capnp` and `thrift` over every emitted file, because a schema can be
byte-stable and still not compile. The **baseline** asserts that it is what v0.2.4
wrote: the recorded runs of the Go tool, below the file header, for every target
and every host. No test rewrites a golden file: a change to one is a change to
every consumer's wire format, and is reviewed as one. [docs/on-kiln.md](docs/on-kiln.md) says how the
baseline and the live comparison work, and
[docs/test-table.md](docs/test-table.md) maps each test of the Go tool to the test
that replaced it. [docs/differences.md](docs/differences.md) lists every
difference from v0.2.4.

CI runs the same checks (`Rust`, `Rust checks` and `Rust baseline`), each job the
line of a recipe. Dependabot pull requests are not auto-merged: walle (the
tpp-walle GitHub App) routes them to Infra & Devops, and a person merges once CI
is green. See [.github/AUTOMATION.md](.github/AUTOMATION.md).

Both the vocabulary and the examples pass kiln's AIP lint with no rules disabled
(`just rust-aip`): a tool that generates schema *from* AIP-shaped protos should not
hold its users to a bar it ducks.

## License

Apache-2.0.
