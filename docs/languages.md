# Languages, cell by cell

What the current `buffers` does for every language that the README names for
every target, on one machine, set against the v0.2.4 tool, and what the nine
languages C, C++, Kotlin, Swift, Dart, Rust, Go, Python and TypeScript do against
their real runtime library. Date: 2026-12-26. Machine: macOS 27.2.1 on Apple
silicon (arm64), Darwin 27.2.0.

## Method

Each cell ran the real generator through `buffers generate --lang LANGUAGE` on
`examples/descriptors.binpb` (the descriptor set of `examples/proto`), once with
the current tool and once with v0.2.4. The cells use the descriptor set because
`examples/buffers.yaml` names it as its source (`proto.descriptor_set`): the
examples import googleapis, and buf has already resolved those imports into the
set. Compiling from source needs those files found on disk; see "Source check"
below.

Then the output was checked:

- **The nine languages**, for every target that supports them, by
  `scripts/langs/real/LANG.sh` against the real runtime library: the code is
  compiled or type-checked, and where the runtime has a FlatBuffers, Cap'n Proto
  or Thrift codec the check builds a message, encodes it, decodes it and compares
  the fields (a round trip). Each script prints one line, the value and the command
  it ran (or the reason it did not).
- **Every other language** by the compiler or parser that was already on the
  machine (`scripts/langs/checks.sh` and `dispatch.sh`): compiled without its runtime
  library, syntax-checked, or generated only.
- **ros and wire** are schema only: the consuming build runs their code generator.

The runtimes are not downloaded by the script. They are in `TOOLS_DIR`, which the
fourth argument names.

## Values

A cell holds one of these values; the text in brackets is the command or the reason.

- **round trip (command)**: the output compiled or type-checked against the real
  runtime, and a program encoded a message with it, decoded it and compared fields.
- **compiled (command)**: the command compiled the output against the real runtime;
  no round trip is written for the cell.
- **type-checked (command)**: a type checker accepted the output.
- **syntax-checked (command)**: the command parsed the output without its runtime
  library; it proves the text is well formed, not that it compiles.
- **generated only (reason)**: files were written, nothing could check them, and
  the reason says why.
- **not run (why)**: the check was not run (a runtime that needs a download, or a
  target that is schema only).
- **fails (first error)**: the generator wrote files and the check failed, or the
  generator itself failed in a way that v0.2.4 does not. The error is the first one.
- **fails as v0.2.4 reports it (text)**: the generator exits non-zero, and v0.2.4
  exits with the same code and the same stderr.

"Same as v0.2.4" compares the exit code, stdout, stderr, the list of files and the
bytes of the files, after replacing the run directory and the tools directory with
placeholders, and the stack addresses that `capnpc-java` prints when it aborts (they
change on every run) with `<addresses>`. `yes` means all are equal, so a cell that
fails does so exactly as in v0.2.4. `no: H16` and `new (N1)` are the two differences,
explained under "Differences from v0.2.4". Nothing was timed.

## Reproduce

```console
$ export KILN=/path/to/kiln   # the kiln the new buffers runs, 0.4.4 here
$ sh scripts/languages.sh NEW_BIN_DIR OLD_BIN_DIR WORK_DIR TOOLS_DIR
```

`NEW_BIN_DIR` and `OLD_BIN_DIR` each hold a `buffers` binary; `WORK_DIR` receives one
directory per cell, with the new run in `new/` and the v0.2.4 run in `old/`. The script
prints the tables below. `TOOLS_DIR` is optional: without it the nine languages get
the older checks (Go offline against the module cache that `GOMODCACHE` names,
typescript, installed by npm into `WORK_DIR/node_modules`, and the others as in
"Method") and the output starts with a line that says so. Generation itself runs
without `GOMODCACHE`, because `capnpc-go` finds its `go.capnp` in the default module
cache; with an empty one the cell fails with `Import failed: /go.capnp`.

What `TOOLS_DIR` sets, because generation needs it (the script prints each line it
applies):

| What | Set from TOOLS_DIR |
|---|---|
| flatcc, for `--lang c` | `flatcc/src/bin` first on `PATH` |
| capnpc-java, for capnp `java` and `kotlin` | `capnp-prefix/bin` last on `PATH` (the installed `capnp` stays the compiler) and `CAPNP_JAVA_PREFIX=TOOLS_DIR/capnp-prefix` |
| capnpc-ts, for capnp `ts` | `npm-capnpc-ts/node_modules/.bin` last on `PATH` (where npm put it) |
| Python 3.14 | nothing is set: `python.sh` runs `python3.14` from `PATH`, because the pycapnp and thrift wheels are built for cpython 3.14 and `python3` here is 3.15 |

The other directories of `TOOLS_DIR` are read by the real scripts: `gomod` (Go
module cache), `cargo-home` (crates), `pip-flatbuffers`, `pip-pycapnp`, `pip-thrift`,
`npm-typescript`, `npm-flatbuffers`, `npm-capnpc-ts`, `npm-capnp-es`,
`flatbuffers-src`, `thrift-src`, `libthrift`, `slf4j`, `coroutines`, `capnp-runtime`,
`kotlinc` and `dart-sdk`. The C++ checks use the headers of the installed
flatbuffers, capnp and thrift (Homebrew), not `TOOLS_DIR`.

Where the tools came from, top-level ones only (the downloads are listed with URL,
size and checksum in the TSV that came with the directory; transitive crates, Go
modules and npm packages are left out):

| Tool | Version |
|---|---|
| flatcc source, built with CMake | 0.6.4 (an archive that the TSV does not list) |
| flatbuffers source, and the `flatbuffers` crate, the Go module, the PyPI wheel | v26.12.11 |
| flatbuffers (npm) | 25.9.23 |
| thrift source, `libthrift` jar, the `thrift` crate, the Go module, the PyPI wheel | 0.25.0 |
| capnproto-java source (built to `capnpc-java` in `capnp-prefix`) and runtime jar | v0.1.16 |
| capnp crate | 0.27.0 |
| capnproto.org/go/capnp/v3 (Go module) | v3.1.0-alpha.2 |
| pycapnp (PyPI wheel) | 2.3.0 |
| capnp-ts and capnpc-ts (npm) | 0.9.4 |
| capnp-es (npm) | 0.0.17 |
| typescript (npm) | 6.0.3 |
| kotlin-compiler | 2.5.0 |
| kotlinx-coroutines-core-jvm jar, slf4j-api jar | 1.11.0, 1.7.36 |
| dart-sdk | 3.14.5 |

## Results

The tables are the output of the script, pasted.

### flatbuffers

| Language | Value | Same as v0.2.4 |
|---|---|---|
| `c` | round trip (cc -std=c11 -fsyntax-only on 18 headers; cc flatcc_main.c libflatccrt.a; run) | new (N1) |
| `cpp` | round trip (c++ -std=c++17 -c per *_generated.h; c++ fb_main.cc; run) | yes |
| `csharp` | generated only (dotnet is not installed) | yes |
| `dart` | round trip (dart analyze (path dependency on flat_buffers); dart run bin/main.dart) | no: N3 |
| `go` | round trip (go build ./..., go run ./roundtrip) | yes |
| `java` | generated only (javac needs the flatbuffers jar, not on this machine) | yes |
| `kotlin` | round trip (kotlinc -cp flatbuffers-java 26.12.11 (built from source) over every generated .kt and Main.kt; java) | yes |
| `kotlin-kmp` | fails (kotlinc -cp flatbuffers-kotlin(built from source) over every generated .kt: generated/flatbuffers-kotlin-kmp/sensors/v1/CreateSensorRequest.kt:30:29: error: unresolved reference 'Sensor'. (15 of 23 files hold only the header)) | yes |
| `lobster` | generated only (lobster is not installed) | yes |
| `lua` | generated only (the generator exited 0 and wrote no file) | yes |
| `nim` | generated only (the generator exited 0 and wrote no file) | yes |
| `php` | generated only (php is not installed) | yes |
| `python` | round trip (python3 -P -s python/flatbuffers.py (PYTHONPATH: pip-flatbuffers, the generated directory)) | yes |
| `rust` | round trip (cargo check --offline, cargo run --offline --bin roundtrip) | no: N2 |
| `swift` | round trip (swift build (package over flatbuffers swift/Sources and the generated files); run Roundtrip) | yes |
| `ts` | round trip (tsc --strict --module nodenext over every .ts and roundtrip.ts, node out/roundtrip.js) | yes |

### capnp

| Language | Value | Same as v0.2.4 |
|---|---|---|
| `c++` | round trip (c++ -std=c++17 -c per *.capnp.c++; link capnp_main.cc with -lcapnp-rpc -lcapnp -lkj-async -lkj; run) | yes |
| `cpp` | round trip (c++ -std=c++17 -c per *.capnp.c++; link capnp_main.cc with -lcapnp-rpc -lcapnp -lkj-async -lkj; run) | yes |
| `go` | fails (go build ./...: sensors/v1/enums.capnp.go:62:24: undefined: capnp sensors/v1/enums.capnp.go:64:28: undefined: capnp sensors/v1/enums.capnp.go:65:9: undefined: capnp ) | yes |
| `rust` | compiled (cargo check --offline) | yes |
| `java` | fails as v0.2.4 reports it (Error: capnp compile -I <dir>/generated/capnp -I <tools>/capnp-prefix/include -o java:<dir>/generated/capnp-java sensors/v1/enums.capnp sensors/v1/geometry.capnp sensors/v1/sensors.capnp sensors/v1/sensors_service.capnp: exit status 1) | yes |
| `kotlin` | fails as v0.2.4 reports it (Error: capnp compile -I <dir>/generated/capnp -I <tools>/capnp-prefix/include -o java:<dir>/generated/capnp-kotlin sensors/v1/enums.capnp sensors/v1/geometry.capnp sensors/v1/sensors.capnp sensors/v1/sensors_service.capnp: exit status 1) | yes |
| `python` | round trip (python3.14 -P -s python/capnp.py (PYTHONPATH: pip-pycapnp, the generated directory)) | yes |
| `ts` | fails (tsc --noEmit --strict over the capnpc-ts output buffers wrote (capnp-ts 0.9.4) and capnp-es 0.0.17: capnpc-ts: out/sensors/v1/sensors.capnp.d.ts(6,60): error TS2307: Cannot find module './buffers/wellknown.capnp.js' or its corresponding type declarations. out/sensors/v1/sensors.capnp.d.ts(7,41): error TS2307: Cannot find module './sensors/v1/enums.capnp.js' or its corresponding type declarations.  (4 of them TS2307); capnp-es: out/sensors/v1/sensors.ts(3,27): error TS2307: Cannot find module './/buffers/wellknown.js' or its corresponding type declarations. out/sensors/v1/sensors.ts(4,41): error TS2307: Cannot find module './/sensors/v1/enums.js' or its corresponding type declarations.  (4 of them TS2307)) | yes |
| `csharp` | fails as v0.2.4 reports it (Error: capnpc-csharp is not on PATH, and capnp needs it to produce csharp.) | yes |

### thrift

| Language | Value | Same as v0.2.4 |
|---|---|---|
| `c_glib` | generated only (no check defined: the Thrift GLib runtime is not on this machine) | no: H16 |
| `cl` | generated only (sbcl is not installed) | no: H16 |
| `cpp` | compiled (c++ -std=c++17 -c per *.cpp) | no: H16 |
| `d` | generated only (dmd is not installed) | no: H16 |
| `dart` | not run (needs pub.dev (lib/dart of apache/thrift depends on: fixnum http logging ), not an approved source) | no: H16 |
| `delphi` | generated only (no Delphi compiler is installed) | no: H16 |
| `erl` | generated only (erlc is not installed) | no: H16 |
| `go` | compiled (go build ./...) | no: H16 |
| `gv` | generated only (graphviz is not installed) | no: H16 |
| `haxe` | generated only (haxe is not installed) | no: H16 |
| `html` | generated only (documentation output, nothing to compile) | no: H16 |
| `java` | generated only (javac needs the libthrift jar, not on this machine) | no: H16 |
| `javame` | generated only (javac needs the libthrift jar, not on this machine) | no: H16 |
| `js` | syntax-checked (node --check) | no: H16 |
| `json` | syntax-checked (python3 -m json.tool) | no: H16 |
| `kotlin` | compiled (kotlinc -cp libthrift:slf4j-api:kotlinx-coroutines-core-jvm over every generated .kt) | no: H16 |
| `lua` | syntax-checked (luajit -bl) | no: H16 |
| `markdown` | generated only (documentation output, nothing to compile) | no: H16 |
| `mmd` | generated only (documentation output, nothing to compile) | no: H16 |
| `netstd` | generated only (dotnet is not installed) | no: H16 |
| `ocaml` | generated only (ocaml is not installed) | no: H16 |
| `perl` | generated only (the Thrift perl runtime is not on this machine) | no: H16 |
| `php` | generated only (php is not installed) | no: H16 |
| `py` | fails (python3.14 -P -s python/thrift.py (PYTHONPATH: pip-thrift, the generated directory): AttributeError: cannot access submodule 'ttypes' of module 'sensors.v1' (most likely due to a circular import)) | no: H16 |
| `rb` | syntax-checked (ruby -c) | no: H16 |
| `rs` | compiled (cargo check --offline) | no: H16 |
| `st` | generated only (no Smalltalk is installed) | no: H16 |
| `swift` | fails as v0.2.4 reports it (Error: this thrift has no "swift" generator.) | no: H16 |
| `xml` | syntax-checked (python3 xml.etree.ElementTree.parse) | no: H16 |
| `xsd` | syntax-checked (python3 xml.etree.ElementTree.parse) | no: H16 |

### ros

| Language | Value | Same as v0.2.4 |
|---|---|---|
| `c` | not run (schema only: the consuming build runs the code generator) | yes |
| `cpp` | not run (schema only: the consuming build runs the code generator) | yes |
| `python` | not run (schema only: the consuming build runs the code generator) | yes |

### wire

| Language | Value | Same as v0.2.4 |
|---|---|---|
| `kotlin` | not run (schema only: the consuming build runs the code generator) | yes |
| `java` | not run (schema only: the consuming build runs the code generator) | yes |
| `swift` | not run (schema only: the consuming build runs the code generator) | yes |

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
| round trip | 9 | 3 | 0 | 0 | 0 | 12 |
| compiled | 0 | 1 | 4 | 0 | 0 | 5 |
| type-checked | 0 | 0 | 0 | 0 | 0 | 0 |
| syntax-checked | 0 | 0 | 6 | 0 | 0 | 6 |
| generated only | 6 | 0 | 17 | 0 | 0 | 23 |
| not run | 0 | 0 | 1 | 3 | 3 | 7 |
| fails as v0.2.4 reports it | 0 | 3 | 1 | 0 | 0 | 4 |
| fails | 1 | 2 | 1 | 0 | 0 | 4 |

### Differences from v0.2.4

Cell flatbuffers/c, new (N1):

    no files to compare

v0.2.4 (exit 1):

    Error: flatbuffers cannot emit "c"; flatc supports: cpp, csharp, dart, go, java, kotlin, kotlin-kmp, lobster, lua, nim, php, python, rust, swift, ts

new (exit 0):


Cell thrift/cpp, no: H16:

    Files old/generated/thrift/sensors/v1/sensors.thrift and new/generated/thrift/sensors/v1/sensors.thrift differ
    Files old/generated/thrift-cpp/sensors/v1/sensors_types.cpp and new/generated/thrift-cpp/sensors/v1/sensors_types.cpp differ
    Files old/generated/thrift-cpp/sensors/v1/sensors_types.h and new/generated/thrift-cpp/sensors/v1/sensors_types.h differ

v0.2.4 (exit 0):

    warning: target: sensors.v1.SensorService.StreamReadings: StreamReadings has no Thrift form — Thrift is one request to one response — so it is emitted as a unary call and the generated client returns a single message
        fix: carry the stream on a transport that has one, and keep this method for the request/response half
    value of v0.2.4: fails (c++ -std=c++17 -c per *.cpp: sensors/v1/sensors_types.h:239:14: error: field has incomplete type 'PointCloud')

new (exit 0):

    warning: target: sensors.v1.SensorService.StreamReadings: StreamReadings has no Thrift form — Thrift is one request to one response — so it is emitted as a unary call and the generated client returns a single message
        fix: carry the stream on a transport that has one, and keep this method for the request/response half

Thrift cells that differ only by the declaration order of sensors.thrift (H16), as thrift/cpp does: c_glib cl d dart delphi erl go gv haxe html java javame js json kotlin lua markdown mmd netstd ocaml perl php py rb rs st swift xml xsd

#### The two differences

- **new (N1): FlatBuffers `c`.** v0.2.4 refuses `c` (`flatbuffers cannot emit "c"`);
  the current tool runs flatcc. See "FlatBuffers C" below.
- **no: H16: every Thrift cell.** The approved declaration order (H16) puts
  `PointCloud` and `ImageFrame` before the structs that hold them in the emitted
  `sensors.thrift`. The lines of the `.thrift` files are the same as v0.2.4's, only in
  another order (the script compares them sorted), so every Thrift language that
  writes files from them differs from v0.2.4 in those files. The value changes for
  one cell only: `cpp` compiled, and failed with v0.2.4 (the Differences section above
  shows the value of v0.2.4 for it, from the same check). The same check was run on the files of v0.2.4 for the six
Thrift cells of the nine languages that wrote files (`cpp`, `dart`, `go`, `kotlin`, `py`, `rs`); only `cpp` gives
another value.

### Why each failing cell fails

Each is a result of the check, not of this tool; "same as v0.2.4" is `yes` for all of
them, so v0.2.4 fails the same way on the same files.

| Cell | What the check found |
|---|---|
| flatbuffers `kotlin-kmp` | `unresolved reference 'Sensor'`: 15 of the 23 files that flatc writes hold only the header |
| capnp `go` | `enums.capnp.go` uses `capnp` without importing it; `buffers` warns of it before it runs: capnpc-go does that for a file that holds only enums |
| capnp `java`, `kotlin` | capnpc-java is found, and aborts on the interface of `sensors_service.proto` (`interfaces not implemented`); `buffers` warns of it first |
| capnp `ts` | `TS2307`: the cross-file imports of both generators are relative to the schema root; `buffers` warns of it first |
| thrift `py` | the four schema files share the namespace `sensors.v1`, so they write one `ttypes.py` and each overwrites the last (only one is in the output); importing it fails |
| thrift `swift` | this thrift (0.25.0) has no swift generator |
| capnp `csharp` | `capnpc-csharp` is not installed |

### Failing cells: what would likely make each pass

Not done; for the maintainer to decide. Each would change what buffers emits or passes to a compiler, so none was done. Each is the same on the files of v0.2.4.

- FlatBuffers Kotlin-KMP: flatc leaves 15 of 23 files with only the header; cause not found.
- Cap'n Proto Go: capnpc-go omits the import in a file that holds only enums; a patched capnpc-go, or one message in that file.
- Cap'n Proto Java and Kotlin: capnpc-java aborts on the service interface (exclude the service with `(buffers.v1.service).targets`), and it writes a class name from the file name `wellknown.capnp` that javac refuses.
- Cap'n Proto TypeScript: cross-file imports resolve only when the schemas are in one directory.
- Thrift Python: the four files share the namespace `sensors.v1`, so one `ttypes.py` overwrites the other; use a namespace per file.
- Thrift Dart: its runtime needs packages from pub.dev, which was not an approved source; not run.

### Known limits, as the new tool prints them

Cell capnp/java (exit 1):

    warning: target: sensors/v1/sensors_service.proto: sensors/v1/sensors_service.proto emits interfaces for SensorService, and capnproto-java implements serialization only — capnpc-java aborts on an interface with "failed: interfaces not implemented" rather than reporting it
        fix: keep the services out of the Java build with (buffers.v1.service).targets, or take Java from the FlatBuffers or Thrift target, both of which generate a service surface
    *** Uncaught exception ***
    main/cpp/capnpc-java.c++:1667: failed: interfaces not implemented
    stack: <addresses>
    java: plugin failed: exit code 1
    Error: capnp compile -I <dir>/generated/capnp -I <tools>/capnp-prefix/include -o java:<dir>/generated/capnp-java sensors/v1/enums.capnp sensors/v1/geometry.capnp sensors/v1/sensors.capnp sensors/v1/sensors_service.capnp: exit status 1

Cell capnp/kotlin (exit 1):

    warning: target: sensors/v1/sensors_service.proto: sensors/v1/sensors_service.proto emits interfaces for SensorService, and capnproto-java implements serialization only — capnpc-java aborts on an interface with "failed: interfaces not implemented" rather than reporting it
        fix: keep the services out of the Java build with (buffers.v1.service).targets, or take Java from the FlatBuffers or Thrift target, both of which generate a service surface
    warning: sensors/v1 declares java_package "com.sensors.v1", but flatc has no Kotlin package option — the Java one does not apply — so the Kotlin output will declare "sensors.v1". Java and Kotlin generated from this schema will not share a package.
        fix: set (buffers.v1.file).namespace to "com.sensors.v1" if the two must agree
    *** Uncaught exception ***
    main/cpp/capnpc-java.c++:1667: failed: interfaces not implemented
    stack: <addresses>
    java: plugin failed: exit code 1
    Error: capnp compile -I <dir>/generated/capnp -I <tools>/capnp-prefix/include -o java:<dir>/generated/capnp-kotlin sensors/v1/enums.capnp sensors/v1/geometry.capnp sensors/v1/sensors.capnp sensors/v1/sensors_service.capnp: exit status 1

Cell capnp/ts (exit 0):

    warning: capnp ts output is emitted into a nested tree, and both TypeScript generators write cross-file imports relative to the schema root rather than to the generated file — every file below the root will import a path that does not exist (error TS2307).
        fix: keep the schema to one directory, or take TypeScript from the FlatBuffers target, whose --ts output resolves across a nested tree

Cell capnp/python (exit 0):

    capnp          pycapnp loads the .capnp at run time rather than generating code, so the emitted schema is the whole deliverable: `capnp.load("<path>.capnp")` (python)

Cell thrift/swift (exit 1):

    warning: target: sensors.v1.SensorService.StreamReadings: StreamReadings has no Thrift form — Thrift is one request to one response — so it is emitted as a unary call and the generated client returns a single message
        fix: carry the stream on a transport that has one, and keep this method for the request/response half
    Error: this thrift has no "swift" generator.
        Thrift's generator set changes between releases — 0.24 dropped swift and added mmd, for one — so a language missing here may exist in another version.
        this build offers: c_glib, cl, cpp, d, dart, delphi, erl, go, gv, haxe, html, java, javame, js, json, kotlin, lua, markdown, mmd, netstd, ocaml, perl, php, py, rb, rs, st, xml, xsd

### Tools

The versions on the machine of this run; `TOOLS_DIR` holds the others (see
"Reproduce").

| Tool | Version |
|---|---|
| flatc | 26.12.11 |
| flatcc | 0.6.4 |
| nanopb (its own section, below) | 0.4.9.3 |
| erpcgen (its own section, below) | 1.14.0 |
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
| tsc | 6.0.3 |
| kotlinc | 2.5.0 |
| dart | 3.14.5 |
| python3.14 | 3.14.11 |
| kiln | 0.4.4 |
| machine | Darwin arm64 |

## What stands out

- **FlatBuffers `lua` and `nim` write no file.** The run exits 0, prints
  `flatbuffers -> generated/flatbuffers-lua (lua)` and v0.2.4 does exactly the
  same. flatc 26.12.11 itself writes nothing for a schema that has a namespace:
  `namespace a.b; table A { x:int; }` gives no file with `flatc --lua` or
  `flatc --nim`, while the same table without a namespace gives `A.lua` and `A.nim`.
- **Thrift `cpp` now compiles** (`c++ -std=c++17 -c` over every file against the
  real thrift headers). With v0.2.4 it failed with `field has incomplete type
  'PointCloud'`: the approved declaration order (H16) puts a struct before the
  structs that hold it.
- **FlatBuffers C, C++, Dart, Go, Kotlin, Python, Rust, Swift and TypeScript round-trip**
  against the real runtime; Kotlin-KMP does not compile (see above).
- **Cap'n Proto C++ and Python round-trip**, Rust compiles, Go, Kotlin and
  TypeScript fail for the reasons the tool warns about.
- **Thrift** compiles for `cpp`, `go`, `rs` and `kotlin`; Dart needs packages from
  pub.dev, which the check does not fetch.
- **TypeScript is checked with the real flatbuffers runtime**: `tsc --strict` over
  every generated file and a round trip run by node. The older check stubbed the
  runtime; that stub (`scripts/langs/flatbuffers.d.ts`) is used only without
  `TOOLS_DIR`.
- **Spellings outside the lists.** FlatBuffers `typescript`, Cap'n Proto `dart`
  and `swift`, and Thrift `ts` and `js:ts` are all refused, with the list of
  languages that are accepted, exactly as v0.2.4 refuses them.

## FlatBuffers C, new since v0.2.4

v0.2.4 has no C for FlatBuffers (`flatc` has no C generator), so the cell has no
v0.2.4 value to equal: v0.2.4 exits 1 with `flatbuffers cannot emit "c"`. C is
compiled by `flatcc` 0.6.4, run as `flatcc -a -I SCHEMA_DIR -o OUT FILE...`, once per
source directory. Install it with `brew install flatcc`; elsewhere build it from
source with CMake (<https://github.com/dvidelabs/flatcc>).

The emitted `.fbs` files are not changed. flatcc 0.6.4 does not know the attribute
`shared`, which the schema uses; so `buffers` copies the schema tree to a temporary
directory, adds `attribute "shared";` on the `namespace` line of the copied files that
use it (only declarations are added, no line moves), runs flatcc there, and removes
the copy, also after a failure. flatcc's messages show your real paths.

`buffers generate -t flatbuffers --lang c` over the examples exits 0 and writes headers
for all five schemas: the reader, builder and verifier headers of each, and flatcc's
common headers. The check (`scripts/langs/real/c.sh`) compiles every reader, builder
and verifier header with `cc -std=c11 -fsyntax-only` against flatcc's `include`, then
links `scripts/langs/real/c/flatcc_main.c` with `libflatccrt.a`: it builds a `Reading`
of `sensors.fbs` (a string, a struct, an integer and a union arm), verifies the
buffer, reads each field back and compares it. The Rust tests are
`crates/buffers-langs/src/tests/flatcc_real.rs`, run with flatcc on `PATH` and
`FLATCC_INCLUDE` naming flatcc's `include` directory.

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

## nanopb, new since v0.2.4

v0.2.4 has no such target. nanopb (<https://jpa.kapsi.fi/nanopb/>) makes C for
microcontrollers from a `.proto`. A struct member needs a size, which a `.proto` does not
give, and nanopb takes it from a `.options` file. The `nanopb` target writes that file, for
each `.proto` the C code needs: the ones to generate, and the ones that declare a type they
use, those of `google.protobuf` too. Nobody writes one by hand.

```yaml
generate:
  - target: nanopb
    languages: [c]        # leave it out to get the .options files only
```

With `c`, `buffers` hands the compiled protos and the `.options` directory to
`nanopb_generator` in one run, and the `.pb.c` and `.pb.h` files land in `nanopb-c`. It
starts no protoc for this. Install the generator with `brew install nanopb` or, in a Python
virtual environment, `pip install nanopb`. The C library (`pb.h`, `pb_encode.c`,
`pb_decode.c`, `pb_common.c`) is part of your firmware and is not copied. The plugin
`protoc-gen-buffers` writes the `.options` files and starts nothing.

### What each field becomes

N is `(buffers.v1.field).max_len` or `fixed_len`. If both are set, `fixed_len` counts.

| Field | `max_len: N` | `fixed_len: N` | No bound |
|---|---|---|---|
| `string` | `max_length:N`: `char f[N+1]`, up to N bytes and the NUL | the same: a string has no fixed form | callback, warning |
| `bytes` | `max_size:N`: a size and N bytes | `max_size:N fixed_length:true`: N bytes, no size | callback, warning |
| repeated number, bool, enum or message | `max_count:N`: a count and N elements | `max_count:N fixed_count:true`: N elements, no count | callback, warning |
| repeated `string` or `bytes` | `max_count:N`, still a callback, warning | `max_count:N fixed_count:true`, still a callback, warning | callback, warning |
| `map` of numbers, enums or messages | `max_count:N`: a count and N entries | `max_count:N fixed_count:true` | callback, warning |
| `map` with a `string` or `bytes` key or value | `max_count:N`; the key or value is a callback in each entry, warning | the same with `fixed_count:true` | callback, warning |
| number, bool, enum | not used | not used | a plain member |
| message | not used | not used | the struct, and `has_f` |
| `optional` | as without it, and `has_f` | as without it, and `has_f` | as without it |
| oneof arm | as the field alone, in a union | as the field alone, in a union | callback, and decoding loses the value: warning |
| `Timestamp`, `Duration`, the number wrappers, `Empty` | not used | not used | the struct of the message |
| `FieldMask`, `Any`, `Struct`, `Value`, `StringValue`, `BytesValue` | not used | not used | holds a callback: warning, and no schema can bound it |
| a message that holds itself | `type:FT_CALLBACK` on the field that closes the circle, warning | the same | the same; a list without a bound is a callback anyway |
| proto2 group | `type:FT_IGNORE`, warning: nanopb has none | the same | the same |
| `skip`, or `targets` without nanopb | `type:FT_IGNORE`; a message: `skip_message:true` | the same | the same |
| service | nothing: nanopb has no services | | |

- **The number on a string is bytes, not characters.** One character can take four bytes in
  UTF-8. nanopb's `max_size` would count the NUL and `max_length` does not, so the target
  uses `max_length` for strings.
- **A list of strings needs two numbers**, how many and how long, and `buffers.v1` has one.
  It counts elements, as it does for ROS. nanopb needs both, so the field stays a callback
  and the warning says so. In a new schema, repeat a message with one bounded string.
- **A callback in a oneof loses its value.** With nanopb 0.4.9.3, `pb_decode` returns true and
  never calls the callback, if the arm is a callback or its message holds one. Everywhere
  else (alone, in a message, in a list, in a map entry) the callback runs. This was run.
- **A fixed field is always sent.** nanopb writes N zero bytes, or N zero elements, for a
  fixed `bytes` or list that the program did not set.
- **A longer value is refused when decoded:** `pb_decode` returns false for one byte or element
  more than the bound, and for any other number than the fixed one.
- **Over 65535** elements or bytes, the C needs `PB_FIELD_32BIT`; without it nanopb's own
  `#error` stops the compiler.
- **`f` and `f_count` in one message do not compile** if `f` is a bounded list: nanopb adds a
  member `f_count`. `buffers` does not look for this.

nanopb keeps the proto field numbers. The target takes no slot, and `buffers.lock` and the
output of every other target are the same bytes with and without it
(`crates/buffers/tests/cli_nanopb.rs`).

### How it was checked

`crates/buffers/tests/cli_nanopb_real.rs` runs nanopb 0.4.9.3 over the protos of
`crates/protoc-gen-buffers/testdata/bounds-nanopb`, compiles the C with
`cc -std=c11 -Wall -Wextra -Werror`, decodes the bytes that protoc wrote from
`crates/buffers/tests/nanopb/bounded.txtpb`, checks the members and their sizes, and encodes
the same bytes again. It needs `nanopb_generator` and `cc` on `PATH`, and `NANOPB_INCLUDE`
naming the directory of nanopb's C library. The C of `examples/proto` was compiled by hand
with the same flags. No microcontroller compiler was used, and nothing ran on a device.

`buffers doctor` and `buffers targets` show the generator and say it is optional; `buffers
doctor --strict` counts it only when the `buffers.yaml` in the working directory asks for `c`
on the `nanopb` target.

## eRPC, new since v0.2.4

v0.2.4 has no such target. eRPC (<https://github.com/EmbeddedRPC/erpc>) calls a function on
another chip, over UART, SPI, shared memory or TCP. The `erpc` target writes the services of
a run, and the messages they use, into one file, `services.erpc`.

```proto
service SensorService {
  option (buffers.v1.service).erpc_id = 7;

  rpc GetReading(GetReadingRequest) returns (Reading);
}
```

```yaml
generate:
  - target: erpc
    languages: [c, python, java]   # leave it out to get services.erpc only
```

With a language, `buffers` runs `erpcgen`, which writes a client and a server for each
service. No package manager that `buffers` knows has `erpcgen`: take it from the
[releases of eRPC](https://github.com/EmbeddedRPC/erpc/releases). The libraries for C, Python
and Java are eRPC's own and are not copied. The plugin `protoc-gen-buffers` writes
`services.erpc` and starts nothing. Give it every service in one run: with buf that is
`strategy: all`, because the default runs it once for each directory, and each run
would write a `services.erpc`.

### What each part becomes

| In the `.proto` | In eRPC |
|---|---|
| service `p.v1.S` | `interface p_v1_S`, with `@id` from `erpc_id` and a `@group`, so its code is in files of its own |
| method `Get` | `p_v1_S_Get(in Request req, out Response resp) -> int32`, with `@id` one more than its slot in `buffers.lock` |
| a request or response with no field | no parameter |
| streaming method | left out, warning |
| message, enum | `struct`, `enum`, named with the package; an enum value has the name of its enum before it |
| `int32` … `fixed64`, `bool`, `float`, `double` | `int32`, `int64`, `uint32`, `uint64`, `bool`, `float`, `double` |
| `string`, `bytes` | `string`, `binary`, with `@max_length` from `max_len` or `fixed_len` |
| repeated | `list<T>`, with `@max_length` from `max_len`; with `fixed_len: N`, the array `T[N]` |
| `map` | `list` of a struct with `key` and `value` |
| `optional` number, bool, enum, string or bytes | `bool has_f` and `f` |
| `optional` message | `list<T>` with one element or none |
| message without `optional` | the struct, always sent |
| oneof `o` | an enum `o_case`, 0 when nothing is set, and a `union o` |
| a message that holds itself | an error that names the circle |
| `skip`, or `targets` without erpc | left out, and with a type also the fields and methods that use it, warning |

- **Both ends must be built from the same `services.erpc`.** eRPC sends the fields one after
  the other, without a number or a name. A client and a server from different versions read
  each other's bytes wrongly, and nothing says so. The other targets allow a field to be
  added; this one does not, unless both ends change together.
- **A service needs an `erpc_id`**, from 1 to 255. A missing one, one used twice in a run and one
  that does not fit are errors. A method past slot 254 is too.
- **The `int32` that a method returns is yours**, for an error code. The C client returns -1
  when the call itself fails.
- **In C every string must be set**, the ones that are not `optional` and the ones that are:
  eRPC takes the length of it. Use `""` and not `NULL`. eRPC frees what a server puts into the
  response, so it must come from `erpc_malloc`.
- **A message must fit eRPC's buffer**, 256 bytes unless you set `ERPC_DEFAULT_BUFFER_SIZE`.
- **`@max_length` is not a check.** erpcgen 1.14.0 writes the same C and Python with it and
  without it. A longer value is accepted.
- **Java has no `uint64` and no oneof.** erpcgen refuses the first, and for the second writes Java
  that sends nothing of it, without an error. `buffers` stops before it runs erpcgen for Java
  and names the line. C and Python have both.
- **Python modules go into a package `services`** in `erpc-python`, because they import each
  other: `from services.services_p_v1_s import client`.
- **eRPC's own `@nullable` is not used.** The Java library of 1.14.0 writes its flag in four
  bytes and the others read one.

`buffers.lock` and the output of every other target are the same bytes with and without this
target (`crates/buffers/tests/cli_erpc.rs`).

### How it was checked

`crates/buffers/tests/cli_erpc_real.rs` runs erpcgen 1.14.0 over the protos of
`crates/protoc-gen-buffers/testdata/calls-erpc`, a message with a field of each kind, and calls
over TCP: a Python client to a C server, a C client to a Python server, and a Java client to a
Python server. Each side compares what it gets with what was sent, with everything set and
with nothing set. It needs `erpcgen`, `cc`, `c++`, `python3` and `javac` on `PATH`, and
`ERPC_HOME` naming the source tree of eRPC. Java compiles with a stand-in for one class of
another library that eRPC's `RequestContext` imports. Only TCP on one computer was used; no
microcontroller compiler, and nothing ran on a device.

`buffers doctor` and `buffers targets` show erpcgen and say it is optional; `buffers doctor
--strict` counts it only when the `buffers.yaml` in the working directory asks the `erpc`
target for a language.

## FlatBuffers Rust and Dart, fixed since v0.2.4

The table was run again on 2026-12-26 after these two fixes. The Rust and Dart cells
are from that run and every other cell came out as before, except the three Kotlin cells
that need `kotlinc`: it was no longer in `TOOLS_DIR`, so they were not run again and
the table keeps their earlier values. The Kotlin output did not change.

**Rust.** `buffers` runs flatc once, over a temporary schema that includes all the
others, with `--rust-module-root-file --gen-all` (`crates/buffers-langs/src/flatcrust.rs`).
The output is a `mod.rs` and one file per type. v0.2.4 wrote one file per schema in
other places; `buffers` does not delete those.

**Dart.** flatc runs as before and `buffers` then corrects the import lines, and the
enum names of other packages (`crates/buffers-langs/src/dartimports.rs`).

Both were also tried on the schemas of the 19 recorded cases that generate for both
languages. What still fails is in flatc's own output:

| Language | Cases that pass | What fails |
|---|---|---|
| Dart | 18 of 19 | a field whose name starts with `_` (Dart makes it private) |
| Rust | 15 of 19 | a message named `A` (it clashes with the name of a generic parameter of flatc's code); a namespace such as `probe.opt.v1` that uses a type of `opt.ns`, which rustc looks up in the inner `opt` |

The four Rust cases are comments, gopkg-none, options and recursion. The cause of
recursion was taken to be the message named `A` and was not confirmed.

## Source check

The descriptor set is not the only source. Three cells were run again with a
config whose source is `proto.paths: [examples/proto]` (plus `proto.imports`
pointing at a directory that holds `buffers/v1/annotations.proto` and
`google/api/*.proto`, the files the descriptor set already contains): flatbuffers
`go`, capnp `c++` and thrift `go`. Each run exited 0, and every generated file
(the schema, the language output and `buffers.lock`) was byte-equal to the
descriptor-set run (flatbuffers go 29 files, capnp c++ 16, thrift go 19). The
only files not compared are `go.mod` and `go.sum`, which the Go check of the
descriptor-set run adds afterwards. The imports are needed: with
`examples/proto` alone, the run fails with `open .../buffers/v1/annotations.proto: no such file or directory`.
This was done with an earlier version of the script and was not repeated for this run.

## Known limits of this table

- **One machine, one set of versions** (the Tools table). A different flatc, thrift
  or capnp changes the generator sets and the results.
- **A round trip is one message.** It proves that the generated code and the real
  runtime agree on one Reading, Sensor or Vector3 (the one named in the command), not
  that every message of the schema works.
- **Not run:** Thrift `dart` needs `fixnum`, `http` and `logging` from pub.dev, which
  the check does not fetch. Java (FlatBuffers, Thrift): Java is not one of the nine, so the older check runs, and it does not look in `TOOLS_DIR` for the jars. C#, Nim, Lobster, PHP, OCaml, Erlang and the other
  generators listed as "not installed": no compiler on the machine.
- **ros and wire** are schema only; nothing is compiled.
- The thrift `perl`, `c_glib` and the Swift thrift cell have no runtime on this
  machine; this thrift has no Swift generator at all.
