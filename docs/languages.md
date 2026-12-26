# Languages, cell by cell

What the current `buffers` does for every language that the README names for
every target, on one machine, set against the v0.2.4 tool. Date: 2026-12-26.
Machine: macOS 27.2.1 on Apple silicon (arm64), Darwin 27.2.0.

Each cell ran the real generator through `buffers generate --lang LANGUAGE` on
`examples/descriptors.binpb` (the descriptor set of `examples/proto`), once with
the current tool and once with v0.2.4. The cells use the descriptor set because
`examples/buffers.yaml` names it as its source (`proto.descriptor_set`): the
examples import googleapis, and buf has already resolved those imports into the
set. Compiling from source needs those files found on disk; see "Source check"
below. Then, where a compiler for the language
was already on the machine, what was generated was compiled or syntax-checked.
Nothing was installed except typescript, with npm, into the work directory.

## Values

A cell holds one of five values:

- **compiled (command)**: the command compiled the output.
- **syntax-checked (command)**: the command parsed the output without its runtime
  library; it proves the text is well formed, not that it type-checks.
- **generated only (reason)**: files were written, nothing could check them, and
  the reason says why.
- **not run (why)**: the cell was not run.
- **fails as v0.2.4 reports it (text)**: the run exits non-zero, and v0.2.4 does
  the same with the same stderr and files. A failure that differs from v0.2.4 is
  shown as **fails (text)**.

"Same as v0.2.4" compares the exit code, stdout, stderr, the list of files and
the bytes of the files, after replacing the run directory with a placeholder.
Nothing was timed.

## Reproduce

```console
$ export KILN=/path/to/kiln   # the kiln the new buffers runs, 0.4.4 here
$ sh scripts/languages.sh NEW_BIN_DIR OLD_BIN_DIR WORK_DIR
```

`NEW_BIN_DIR` and `OLD_BIN_DIR` each hold a `buffers` binary; `WORK_DIR` receives
one directory per cell, with the new run in `new/` and the v0.2.4 run in `old/`.
The script prints the tables below, and the Go checks run offline against the
module cache that `GOMODCACHE` names. Generation itself runs without
`GOMODCACHE`, because `capnpc-go` finds its `go.capnp` in the default module
cache; with an empty one the cell fails with `Import failed: /go.capnp`.
The checks are in `scripts/langs/`.

## Results

### flatbuffers

| Language | Value | Same as v0.2.4 |
|---|---|---|
| `cpp` | syntax-checked (clang++ -std=c++17 -fsyntax-only) | yes |
| `csharp` | generated only (dotnet is not installed) | yes |
| `dart` | generated only (dart is not installed) | yes |
| `go` | compiled (go build ./...) | yes |
| `java` | generated only (javac needs the flatbuffers jar, not on this machine) | yes |
| `kotlin` | generated only (kotlinc is not installed) | yes |
| `kotlin-kmp` | generated only (kotlinc is not installed) | yes |
| `lobster` | generated only (lobster is not installed) | yes |
| `lua` | generated only (the generator exited 0 and wrote no file) | yes |
| `nim` | generated only (the generator exited 0 and wrote no file) | yes |
| `php` | generated only (php is not installed) | yes |
| `python` | syntax-checked (python3 -m py_compile) | yes |
| `rust` | syntax-checked (rustfmt --emit stdout) | yes |
| `swift` | syntax-checked (swiftc -parse) | yes |
| `ts` | syntax-checked (tsc --noEmit --strict, flatbuffers runtime stubbed) | yes |

### flatbuffers C, new since v0.2.4

v0.2.4 has no C for FlatBuffers (`flatc` has no C generator), so these cells have
no v0.2.4 value to equal. C is compiled by `flatcc` 0.6.4, run as
`flatcc -a -I SCHEMA_DIR -o OUT FILE...`, once per source directory. Install it with
`brew install flatcc`; elsewhere build it from source with CMake
(<https://github.com/dvidelabs/flatcc>). They are not part of the counts below.

The emitted `.fbs` files are not changed. flatcc 0.6.4 does not know the attribute
`shared`, which the schema uses; so `buffers` copies the schema tree to a temporary
directory, adds `attribute "shared";` on the `namespace` line of the copied files that
use it (only declarations are added, no line moves), runs flatcc there, and removes
the copy, also after a failure. flatcc's messages show your real paths.

| File | Value |
|---|---|
| `sensors/v1/enums.fbs`, `geometry.fbs`, `sensors.fbs`, `sensors_service.fbs`, `buffers/wellknown.fbs` | compiled: reader, builder and verifier headers, each accepted by `cc -std=c11 -fsyntax-only` |

`buffers generate -t flatbuffers --lang c` over the examples exits 0 and writes headers
for all five schemas. The checks are `crates/buffers-langs/src/tests/flatcc_real.rs`,
run with flatcc on `PATH` and `FLATCC_INCLUDE` naming flatcc's `include` directory.

What flatcc still refuses has no workaround. The run exits 1 with
`Error: flatcc cannot compile FILE: it has CONSTRUCT, which flatcc does not support and
buffers does not work around; flatcc says: <flatcc's line>`:

| Construct | flatcc says (after `error:`) |
|---|---|
| an enum with no zero value | `enum type requires an explicit initializer because it has no 0 value` |
| two types of one name | `symbol already defined` |
| a dotted type name | `'.': Declaration expected` |
| a vector of vectors | `vector type can only be one-dimensional` |
| a reference to a type no schema declares | `unknown type reference` |

A message that is not one of these ends as any compiler's failure does: flatcc's
text, then `Error: flatcc -a ...: exit status N`.

Of the 133 emitted `.fbs` files checked by hand (the examples and every flatbuffers
output of the recorded baseline), 108 are accepted and 25 refused:

| Case (file) | Refused files | Construct |
|---|---|---|
| enums (legacy.fbs) | 3 | an enum with no zero value |
| options (svc.fbs) | 3 | an enum with no zero value |
| proto2 (legacy.fbs) | 3 | an enum with no zero value |
| editions-2023 (ed.fbs) | 1 | an enum with no zero value |
| nested (nested.fbs) | 3 | two types of one name |
| oneofs (oneofs.fbs) | 3 | a dotted type name |
| proto3 (scalars.fbs, other.fbs) | 6 | a vector of vectors |
| wkt (wkt.fbs) | 3 | a reference to a type no schema declares |

`buffers doctor` and `buffers targets` show flatcc and say it is optional.
`buffers doctor --strict` counts it as missing only when the `buffers.yaml` in the
working directory asks for language `c` on the `flatbuffers` target.

### capnp

| Language | Value | Same as v0.2.4 |
|---|---|---|
| `c++` | compiled (clang++ -std=c++17 -c) | yes |
| `cpp` | compiled (clang++ -std=c++17 -c) | yes |
| `go` | generated only (runtime module not in the cache) | yes |
| `rust` | syntax-checked (rustfmt --emit stdout) | yes |
| `java` | fails as v0.2.4 reports it (Error: capnpc-java is not on PATH, and capnp needs it to produce java.) | yes |
| `kotlin` | fails as v0.2.4 reports it (Error: capnpc-java is not on PATH, and capnp needs it to produce kotlin.) | yes |
| `python` | generated only (runtime-loaded: python compiles nothing, pycapnp is not installed) | yes |
| `ts` | fails as v0.2.4 reports it (Error: capnpc-ts is not on PATH, and capnp needs it to produce ts.) | yes |
| `csharp` | fails as v0.2.4 reports it (Error: capnpc-csharp is not on PATH, and capnp needs it to produce csharp.) | yes |

### thrift

| Language | Value | Same as v0.2.4 |
|---|---|---|
| `c_glib` | generated only (no check defined: the Thrift GLib runtime is not on this machine) | yes |
| `cl` | generated only (sbcl is not installed) | yes |
| `cpp` | generated only (the check failed, clang++ -std=c++17 -c: generated/thrift-cpp/sensors/v1/sensors_types.h:239:14: error: field has incomplete type 'PointCloud') | yes |
| `d` | generated only (dmd is not installed) | yes |
| `dart` | generated only (dart is not installed) | yes |
| `delphi` | generated only (no Delphi compiler is installed) | yes |
| `erl` | generated only (erlc is not installed) | yes |
| `go` | compiled (go build ./...) | yes |
| `gv` | generated only (graphviz is not installed) | yes |
| `haxe` | generated only (haxe is not installed) | yes |
| `html` | generated only (documentation output, nothing to compile) | yes |
| `java` | generated only (javac needs the libthrift jar, not on this machine) | yes |
| `javame` | generated only (javac needs the libthrift jar, not on this machine) | yes |
| `js` | syntax-checked (node --check) | yes |
| `json` | syntax-checked (python3 -m json.tool) | yes |
| `kotlin` | generated only (kotlinc is not installed) | yes |
| `lua` | syntax-checked (luajit -bl) | yes |
| `markdown` | generated only (documentation output, nothing to compile) | yes |
| `mmd` | generated only (documentation output, nothing to compile) | yes |
| `netstd` | generated only (dotnet is not installed) | yes |
| `ocaml` | generated only (ocaml is not installed) | yes |
| `perl` | generated only (the Thrift perl runtime is not on this machine) | yes |
| `php` | generated only (php is not installed) | yes |
| `py` | syntax-checked (python3 -m py_compile) | yes |
| `rb` | syntax-checked (ruby -c) | yes |
| `rs` | syntax-checked (rustfmt --emit stdout) | yes |
| `st` | generated only (no Smalltalk is installed) | yes |
| `swift` | fails as v0.2.4 reports it (Error: this thrift has no "swift" generator.) | yes |
| `xml` | syntax-checked (python3 xml.etree.ElementTree.parse) | yes |
| `xsd` | syntax-checked (python3 xml.etree.ElementTree.parse) | yes |

### ros

| Language | Value | Same as v0.2.4 |
|---|---|---|
| `c` | generated only (schema only: the consuming build runs the code generator) | yes |
| `cpp` | generated only (schema only: the consuming build runs the code generator) | yes |
| `python` | generated only (schema only: the consuming build runs the code generator) | yes |

### wire

| Language | Value | Same as v0.2.4 |
|---|---|---|
| `kotlin` | generated only (schema only: the consuming build runs the code generator) | yes |
| `java` | generated only (schema only: the consuming build runs the code generator) | yes |
| `swift` | generated only (schema only: the consuming build runs the code generator) | yes |

### Named by the README table, outside the lists

| Language | Value | Same as v0.2.4 |
|---|---|---|
| `flatbuffers typescript` | fails as v0.2.4 reports it (Error: flatbuffers cannot emit "typescript"; flatc supports: cpp, csharp, dart, go, java, kotlin, kotlin-kmp, lobster, lua, nim, php, python, rust, swift, ts) | yes |
| `capnp dart` | fails as v0.2.4 reports it (Error: capnp cannot emit "dart"; supported: c++, cpp, go, rust, java, kotlin, python, ts, csharp) | yes |
| `capnp swift` | fails as v0.2.4 reports it (Error: capnp cannot emit "swift"; supported: c++, cpp, go, rust, java, kotlin, python, ts, csharp) | yes |
| `thrift ts` | fails as v0.2.4 reports it (Error: thrift cannot emit "ts"; supported: c_glib, cl, cpp, d, dart, delphi, erl, go, gv, haxe, html, java, javame, js, json, kotlin, lua, markdown, mmd, netstd, ocaml, perl, php, py, rb, rs, st, swift, xml, xsd) | yes |
| `thrift js:ts` | fails as v0.2.4 reports it (Error: thrift cannot emit "js:ts"; supported: c_glib, cl, cpp, d, dart, delphi, erl, go, gv, haxe, html, java, javame, js, json, kotlin, lua, markdown, mmd, netstd, ocaml, perl, php, py, rb, rs, st, swift, xml, xsd) | yes |

### Counts (the five lists, extra cells left out)

| Value | flatbuffers | capnp | thrift | ros | wire | all |
|---|---|---|---|---|---|---|
| compiled | 1 | 2 | 1 | 0 | 0 | 4 |
| syntax-checked | 5 | 1 | 8 | 0 | 0 | 14 |
| generated only | 9 | 2 | 20 | 3 | 3 | 37 |
| not run | 0 | 0 | 0 | 0 | 0 | 0 |
| fails as v0.2.4 reports it | 0 | 4 | 1 | 0 | 0 | 5 |
| fails | 0 | 0 | 0 | 0 | 0 | 0 |

### Differences from v0.2.4

None.

### Known limits, as the new tool prints them

Cell capnp/java (exit 1):

    warning: target: sensors/v1/sensors_service.proto: sensors/v1/sensors_service.proto emits interfaces for SensorService, and capnproto-java implements serialization only — capnpc-java aborts on an interface with "failed: interfaces not implemented" rather than reporting it
        fix: keep the services out of the Java build with (buffers.v1.service).targets, or take Java from the FlatBuffers or Thrift target, both of which generate a service surface
    Error: capnpc-java is not on PATH, and capnp needs it to produce java.
        Cap'n Proto ships only the C++ generator; every other language is a separate plugin.
        install: see https://github.com/capnproto/capnproto-java

Cell capnp/kotlin (exit 1):

    warning: target: sensors/v1/sensors_service.proto: sensors/v1/sensors_service.proto emits interfaces for SensorService, and capnproto-java implements serialization only — capnpc-java aborts on an interface with "failed: interfaces not implemented" rather than reporting it
        fix: keep the services out of the Java build with (buffers.v1.service).targets, or take Java from the FlatBuffers or Thrift target, both of which generate a service surface
    warning: sensors/v1 declares java_package "com.sensors.v1", but flatc has no Kotlin package option — the Java one does not apply — so the Kotlin output will declare "sensors.v1". Java and Kotlin generated from this schema will not share a package.
        fix: set (buffers.v1.file).namespace to "com.sensors.v1" if the two must agree
    Error: capnpc-java is not on PATH, and capnp needs it to produce kotlin.
        Cap'n Proto ships only the C++ generator; every other language is a separate plugin.
        install: see https://github.com/capnproto/capnproto-java

Cell capnp/ts (exit 1):

    warning: capnp ts output is emitted into a nested tree, and both TypeScript generators write cross-file imports relative to the schema root rather than to the generated file — every file below the root will import a path that does not exist (error TS2307).
        fix: keep the schema to one directory, or take TypeScript from the FlatBuffers target, whose --ts output resolves across a nested tree
    Error: capnpc-ts is not on PATH, and capnp needs it to produce ts.
        Cap'n Proto ships only the C++ generator; every other language is a separate plugin.
        install: npm install -g capnpc-ts

Cell capnp/python (exit 0):

    capnp          pycapnp loads the .capnp at run time rather than generating code, so the emitted schema is the whole deliverable: `capnp.load("<path>.capnp")` (python)

Cell thrift/swift (exit 1):

    warning: target: sensors.v1.SensorService.StreamReadings: StreamReadings has no Thrift form — Thrift is one request to one response — so it is emitted as a unary call and the generated client returns a single message
        fix: carry the stream on a transport that has one, and keep this method for the request/response half
    Error: this thrift has no "swift" generator.
        Thrift's generator set changes between releases — 0.24 dropped swift and added mmd, for one — so a language missing here may exist in another version.
        this build offers: c_glib, cl, cpp, d, dart, delphi, erl, go, gv, haxe, html, java, javame, js, json, kotlin, lua, markdown, mmd, netstd, ocaml, perl, php, py, rb, rs, st, xml, xsd

### Tools

| Tool | Version |
|---|---|
| flatc | 26.12.11 |
| flatcc | 0.6.4 |
| capnp | 1.6.1 |
| thrift | 0.25.0 |
| go | go1.27.5 |
| javac | 21.0.13.1 |
| swiftc | 6.4.4 |
| rustc | 1.100.1 |
| python3 | 3.15.3 |
| ruby | 4.0.10 |
| node | v26.15.1 |
| clang++ | 21.0.0 |
| luajit | 2.1.1795877850 |
| tsc | 7.1.2 |
| kiln | 0.4.4 |
| machine | Darwin arm64 |

## What stands out

- **FlatBuffers `lua` and `nim` write no file.** The run exits 0, prints
  `flatbuffers -> generated/flatbuffers-lua (lua)` and v0.2.4 does exactly the
  same. flatc 26.12.11 itself writes nothing for a schema that has a namespace:
  `namespace a.b; table A { x:int; }` gives no file with `flatc --lua` or
  `flatc --nim`, while the same table without a namespace gives `A.lua` and `A.nim`.
- **Thrift `cpp` is generated but does not compile.** clang++ rejects
  `sensors_types.h` with `field has incomplete type 'PointCloud'` (and
  `ImageFrame`); the files are the same as v0.2.4's.
- **Cap'n Proto Go** prints the enums-only warning and then generates. Its
  runtime, `capnproto.org/go/capnp/v3`, is not in the module cache, so nothing
  was built.
- **TypeScript under FlatBuffers** was checked with `tsc --noEmit --strict`
  over every generated file, with the flatbuffers runtime replaced by
  `scripts/langs/flatbuffers.d.ts`, because the package is not on the machine.
  The relative imports across the tree are real; the runtime's types are not.
- **No cell differs from v0.2.4.** A first pass found one difference: in the
  four `kotlin` and `kotlin-kmp` cells (flatbuffers, capnp, thrift) the fix line of
  the java_package warning suggested `"sensors.v1"` where v0.2.4 suggests
  `"com.sensors.v1"`. It was corrected in the code (commit "fix(cli): the Kotlin
  warning suggests the java_package") and the table was run again on the corrected
  binaries: every cell is now the same as v0.2.4.
- **Spellings outside the lists.** FlatBuffers `typescript`, Cap'n Proto `dart`
  and `swift`, and Thrift `ts` and `js:ts` are all refused, with the list of
  languages that are accepted, exactly as v0.2.4 refuses them.
## Source check

The descriptor set is not the only source. Three cells were run again with a
config whose source is `proto.paths: [examples/proto]` (plus `proto.imports`
pointing at a directory that holds `buffers/v1/annotations.proto` and
`google/api/*.proto`, the files the descriptor set already contains): flatbuffers
`go`, capnp `c++` and thrift `go`. Each run exited 0, and every generated file
(the schema, the language output and `buffers.lock`) is byte-equal to the
descriptor-set run (flatbuffers go 29 files, capnp c++ 16, thrift go 19). The
only files not compared are `go.mod` and `go.sum`, which the Go check of the
descriptor-set run adds afterwards. The imports are needed: with
`examples/proto` alone, the run fails with `open .../buffers/v1/annotations.proto: no such file or directory`.

## Not run, and not checked here

- Java (FlatBuffers, Thrift): `javac` exists but not the flatbuffers or libthrift
  jar. Swift, Rust and Python runtimes are absent too, hence the syntax checks.
- Kotlin, Dart, PHP, C#, Nim, Lobster, OCaml, Erlang and the other generators
  listed as "not installed": no compiler on the machine, nothing was downloaded.
- Cap'n Proto Java, Kotlin, TypeScript and C#: `capnpc-java`, `capnpc-ts` and
  `capnpc-csharp` are not installed, so the README's statements about their output
  (that Java and Kotlin abort on an interface, that the TypeScript imports do not
  resolve) were not checked here; only the tool's own warnings were read.
- Cap'n Proto Python: the pycapnp round trip the README describes was not repeated;
  pycapnp is not installed.
- Thrift's generator set on other versions (the README's remark about Swift on
  0.24 and on Ubuntu's package) was not checked; this machine has thrift 0.25.0.
