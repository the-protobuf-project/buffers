# Timing

How long the plugin takes, for each target, under each host. The old tool is the
Go plugin (v0.2.4). The new tool is the Rust plugin on kiln 0.4.4. The same
scripts time both, so the two columns can be compared.

## Method

Three scripts in `scripts/bench` do the work.

- `case-examples.sh OUT_DIR` copies `examples/proto` and the include files the
  baseline cases use into a case directory.
- `gen-large.sh OUT_DIR [FILES] [MESSAGES_PER_FILE]` writes a synthetic tree.
  It is the same on every call: no random numbers and no dates. The files sit
  in four packages that import each other. Each message has scalar, repeated,
  map, oneof, nested message, nested enum and cross-file fields. Every second
  file has a service with unary, server-streaming, client-streaming and
  bidirectional methods. Some messages and fields carry `buffers.v1` options.
  The defaults are 24 files with 40 messages each; pass other numbers for a
  larger or smaller tree.
- `time.sh BIN_DIR CASE_DIR LABEL [RUNS]` times the plugin in BIN_DIR on the case
  in CASE_DIR. It prints one tab-separated line per cell.

Why the two cases: `examples/proto` is the largest real input in the repository
(4 files, 16 messages, 451 lines; the largest baseline case has 4 files, 9
messages, 115 lines, and the other protos are smaller still). It is small, so
the synthetic case shows how the time grows.

**Hosts.** `kiln` runs the plugin with `--emit=buffers=DIR`, `buf` with
`buf generate` and `protoc` with `--buffers_out`. Each run is one target. The
five targets are flatbuffers, capnp, thrift, ros and wire.

**Cold and warm.** A plugin built on kiln-abi, started by `buf` or `protoc`,
starts kiln and keeps kiln's Context in a cache directory
(`KILN_PLUGIN_CACHE`). Cold means the cache directory is emptied before every
measured run. Warm means one run that is not measured fills it first. Under
`kiln` the plugin gets the graph in the request, so no cache is used. The old
Go plugin has no such cache: its cells are marked "no cache".

**Runs.** Eleven measured runs per cell, never fewer. The table shows the
median. The script also prints the minimum, the maximum and every time. Times
are wall-clock milliseconds of the host command only. Every run uses a new
work directory, a new copy of the inputs and a new copy of the lock state. A
run that fails stops the script, and its time is not recorded.

**Versions and machine.** kiln 0.4.4, buf 1.76.0, protoc 37.0 (libprotoc), on
an Apple silicon laptop with 14 cores and 36 GB of memory, macOS. Other
programs on the machine can disturb the numbers: a quiet machine gives the
tightest ones, and the minimum and maximum show the spread.

## How to fill the table

```sh
sh scripts/bench/case-examples.sh DIR/examples
sh scripts/bench/gen-large.sh DIR/large
KILN=/path/to/kiln sh scripts/bench/time.sh OLD_BIN DIR/examples old
KILN=/path/to/kiln sh scripts/bench/time.sh OLD_BIN DIR/large old
KILN=/path/to/kiln sh scripts/bench/time.sh NEW_BIN DIR/examples new
KILN=/path/to/kiln sh scripts/bench/time.sh NEW_BIN DIR/large new
```

OLD_BIN and NEW_BIN each hold a `protoc-gen-buffers`. `buf` and `protoc` must
be on PATH. Whether the plugin has a cache is found by looking for
`KILN_PLUGIN_CACHE` in its binary; set `PLUGIN_CACHE=yes` or `no` to say it.

## Median times in milliseconds

For the `kiln` host the new tool has one value, in the cold column; its warm
column stays empty.

| Case | Host | Target | Old (no cache) | New cold | New warm |
| --- | --- | --- | --- | --- | --- |
| examples | kiln | flatbuffers | | | |
| examples | kiln | capnp | | | |
| examples | kiln | thrift | | | |
| examples | kiln | ros | | | |
| examples | kiln | wire | | | |
| examples | buf | flatbuffers | | | |
| examples | buf | capnp | | | |
| examples | buf | thrift | | | |
| examples | buf | ros | | | |
| examples | buf | wire | | | |
| examples | protoc | flatbuffers | | | |
| examples | protoc | capnp | | | |
| examples | protoc | thrift | | | |
| examples | protoc | ros | | | |
| examples | protoc | wire | | | |
| large | kiln | flatbuffers | | | |
| large | kiln | capnp | | | |
| large | kiln | thrift | | | |
| large | kiln | ros | | | |
| large | kiln | wire | | | |
| large | buf | flatbuffers | | | |
| large | buf | capnp | | | |
| large | buf | thrift | | | |
| large | buf | ros | | | |
| large | buf | wire | | | |
| large | protoc | flatbuffers | | | |
| large | protoc | capnp | | | |
| large | protoc | thrift | | | |
| large | protoc | ros | | | |
| large | protoc | wire | | | |
