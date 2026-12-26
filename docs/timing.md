# Timing

How long the plugin takes, for each target, under each host. The old tool is the
Go plugin (v0.2.4). The new tool is the Rust plugin on kiln 0.4.4. The same
scripts time both, so the two columns can be compared.

## Cold and warm, in plain words

The new plugin asks kiln to compile your protos, and kiln's answer (its
Context) can be kept on disk. **Cold** is a run that finds nothing kept and so
pays for kiln's work. **Warm** is a run that finds the answer already kept by an
earlier run and reads it. The old plugin did all of this in its own process and
keeps nothing, so it has one number, "no cache". Under `kiln` itself the answer
comes in the request, so there is one number there too.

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
  larger or smaller tree. A message is `M<file>x<n>` and a method is
  `Get<file>`, `Update<file>` and so on, so every method name and every ROS
  message name is unique within its package.
- `time.sh BIN_DIR CASE_DIR LABEL [RUNS]` times the plugin in BIN_DIR on the case
  in CASE_DIR. It prints one tab-separated line per cell. `HOSTS`, `TARGETS` and
  `STATES` (see the header of the script) narrow it to one cell, so that a driver
  can alternate the old and the new plugin cell by cell.

Why the two cases: `examples/proto` is the largest real input in the repository
(4 files, 16 messages, 451 lines; the largest baseline case has 4 files, 9
messages, 115 lines, and the other protos are smaller still). It is small, so
the synthetic case shows how the time grows.

**Hosts.** `kiln` runs the plugin with `--emit=buffers=DIR`, `buf` with
`buf generate` and `protoc` with `--buffers_out`. Each run is one target. The
five targets are flatbuffers, capnp, thrift, ros and wire.

**Cold and warm.** See the plain words above. A plugin built on kiln-abi, started
by `buf` or `protoc`, starts kiln and keeps kiln's Context in a cache directory
(`KILN_PLUGIN_CACHE`). Cold means the cache directory is emptied before every
measured run. Warm means one run that is not measured fills it first. Under
`kiln` the plugin gets the graph in the request, so no cache is used; that cell
is shown in the cold column. The old Go plugin has no such cache: its cells are
marked "no cache".

**Runs.** Eleven measured runs per cell, never fewer. The table shows the
median. The script also prints the minimum, the maximum and every time. Times
are wall-clock milliseconds of the host command only. Every run uses a new
work directory, a new copy of the inputs and a new copy of the lock state. A
run that fails stops the script, and its time is not recorded.

**Order.** Old and new alternate by cell, in one session: for each case, host
and target the old plugin is timed first, then the new one cold, then the new one
warm, and then the next cell. Background load therefore falls on both alike. A
driver (not part of the repository) called `time.sh` once per cell in that
order. Before each host block (`kiln`, `buf`, `protoc`) of each case it read
the 1-minute load average and started only when it was below 5; otherwise it
waited a minute and looked again, at most 20 minutes for a block and 60 minutes
in all. A block that did not get below 5 in time would be "not measured: load";
none was lost this way. Each cell goes to the raw file as case, host, target,
tool, cache, runs, median, minimum, maximum and every time.

**Versions.** kiln 0.4.4, buf 1.76.0, protoc 37.0 (libprotoc).

## Machine, load and date

Measured on 2026-12-26 on an Apple silicon laptop with 14 cores and 36 GB of
memory, macOS 27.2.1, with kiln 0.4.4, buf 1.76.0 and protoc 37.0 (libprotoc).

Binaries. New: the release build of `protoc-gen-buffers` (`cargo build --release
--locked -p protoc-gen-buffers`), 3912192 bytes. Old: the v0.2.4 Go build made by
`scripts/release/build-old.sh v0.2.4` (`go build -buildvcs=false`, the way the
baseline was built), 9455330 bytes.

Load. The machine was shared with other programs (14 users logged in), so the
spread (minimum and maximum) matters as much as the median. The 1-minute load
average, read before each host block, and what the rule did:

| Time | Case, host | Load (1 min) | Action |
| --- | --- | --- | --- |
| 17:34:15 | examples, kiln | 5.83 | wait: 5 or more (the release build had just ended) |
| 17:35:15 | examples, kiln | 4.64 | start |
| 17:35:26 | examples, buf | 4.61 | start |
| 17:35:44 | examples, protoc | 4.35 | start |
| 17:36:12 | large, kiln | 4.05 | start |
| 17:38:03 | large, buf | 4.68 | start |
| 17:39:57 | large, protoc | 15.67 | wait, one reading a minute: 12.61, 9.94, 6.40, 6.04, 11.01, 6.67, 5.87 |
| 17:47:58 | large, protoc | 4.92 | start (8 minutes of waiting) |
| 17:57:46 | large, buf, capnp and ros, again | 4.37 | start (see below) |

After the last run, at 17:59, the load average was 10.83 (1 minute). The load was
read before each block and not during it, so a block can have met more. The
large cells under `buf` and `protoc` are the ones to read with their minimum
and maximum in view.

## The two cases

| Case | Files | Messages | Lines |
| --- | --- | --- | --- |
| examples | 4 | 16 | 451 |
| large | 24 | 960 top-level (1728 with nested messages) | 30639 |

## What is measured and what is not

Every cell has an old and a new number from eleven measured runs, as
`median (minimum-maximum)` in milliseconds, under all three hosts and for all
five targets. Nothing is an estimate and nothing was left out.

Two cells were measured twice. In the first pass the new plugin's cold cells for
large, `buf`, capnp and ros each stopped on a run that failed:
`parse buffers.lock: yaml: unmarshal errors` (a torn read of the lock) in the
first and `parse buffers.lock: EOF` in the second. `time.sh` records nothing for a
failed run, so these two cells were timed again, old then new, with the load at
4.37, and the second pass passed at the first attempt. The first-pass rows of the
old plugin for these two cells are replaced by the second-pass rows, so that the
pair comes from one moment. For these two cells the warm numbers (376.4 and 577.2) are from the first pass, when the old plugin measured 325.1 (capnp) and 562.7 (ros); the raw file keeps both passes. This is the lock race of `buf` with several proto
directories described at the end of this file. The old plugin did not fail in
any of its runs here.

In the large case the `ros` target is the slowest target under every host, for both plugins.

## Repeating it

```sh
sh scripts/release/build-old.sh v0.2.4 OLD_BIN
cargo build --release --locked -p protoc-gen-buffers   # copy the binary to NEW_BIN
sh scripts/bench/case-examples.sh DIR/case-examples
sh scripts/bench/gen-large.sh DIR/case-large
# one cell: old, then new cold, then new warm
HOSTS=buf TARGETS=wire STATES=cold KILN=/path/to/kiln sh scripts/bench/time.sh NEW_BIN DIR/case-large new
```

OLD_BIN and NEW_BIN each hold a `protoc-gen-buffers`. `buf` and `protoc` must be
on PATH. Whether the plugin has a cache is found by looking for
`KILN_PLUGIN_CACHE` in its binary (the old one has none); set `PLUGIN_CACHE=yes`
or `no` to say it. Without `HOSTS`, `TARGETS` and `STATES` the script times every
cell.

## Median times in milliseconds

Each cell is `median (minimum-maximum)` of 11 runs. For the `kiln` host the new
tool has one value, in the cold column; its warm column stays empty.

| Case | Host | Target | Old (no cache) | New cold | New warm |
| --- | --- | --- | --- | --- | --- |
| examples | kiln | flatbuffers | 48.0 (38.1-176.6) | 34.9 (34.3-373.8) |  |
| examples | kiln | capnp | 37.9 (35.5-40.3) | 36.6 (34.6-37.0) |  |
| examples | kiln | thrift | 40.9 (37.4-43.2) | 38.1 (36.4-41.6) |  |
| examples | kiln | ros | 53.9 (39.4-216.9) | 36.8 (35.1-39.7) |  |
| examples | kiln | wire | 38.6 (37.4-41.5) | 39.3 (36.2-41.3) |  |
| examples | buf | flatbuffers | 41.5 (40.6-225.3) | 63.4 (62.0-68.8) | 46.5 (37.8-77.7) |
| examples | buf | capnp | 43.1 (40.9-53.4) | 66.2 (60.3-71.4) | 37.1 (35.5-42.2) |
| examples | buf | thrift | 35.8 (35.2-37.2) | 61.6 (57.6-69.1) | 38.1 (37.3-42.1) |
| examples | buf | ros | 40.3 (38.0-43.5) | 63.8 (62.2-64.2) | 40.4 (39.8-40.8) |
| examples | buf | wire | 40.0 (38.8-41.7) | 64.6 (60.8-70.7) | 37.6 (35.8-39.7) |
| examples | protoc | flatbuffers | 91.2 (89.6-112.0) | 112.3 (111.1-126.8) | 89.0 (87.9-92.9) |
| examples | protoc | capnp | 93.6 (91.0-105.3) | 118.4 (114.2-125.8) | 90.6 (90.0-95.1) |
| examples | protoc | thrift | 92.8 (91.5-93.8) | 116.1 (112.9-119.2) | 94.9 (92.4-96.9) |
| examples | protoc | ros | 98.3 (95.3-103.4) | 120.0 (115.9-154.4) | 95.2 (91.9-103.6) |
| examples | protoc | wire | 90.5 (89.7-95.9) | 116.3 (112.8-140.9) | 94.6 (92.7-100.9) |
| large | kiln | flatbuffers | 758.0 (716.8-9708.5) | 793.9 (732.6-932.6) |  |
| large | kiln | capnp | 782.9 (751.4-812.8) | 760.5 (731.8-799.4) |  |
| large | kiln | thrift | 751.9 (745.2-766.6) | 767.6 (738.9-789.3) |  |
| large | kiln | ros | 1009.1 (972.2-1050.5) | 1029.1 (999.4-1124.8) |  |
| large | kiln | wire | 743.1 (720.7-778.3) | 741.5 (721.8-782.5) |  |
| large | buf | flatbuffers | 307.4 (296.1-409.4) | 780.9 (726.0-6228.2) | 408.2 (337.0-655.7) |
| large | buf | capnp | 288.8 (278.4-588.6) | 757.3 (700.8-837.6) | 376.4 (349.6-408.5) |
| large | buf | thrift | 304.7 (286.4-381.9) | 905.6 (798.9-2378.5) | 424.5 (334.3-502.3) |
| large | buf | ros | 441.6 (428.3-474.8) | 857.9 (837.8-899.2) | 577.2 (477.1-1011.9) |
| large | buf | wire | 414.4 (297.5-498.3) | 924.3 (876.7-1132.9) | 545.8 (449.1-629.6) |
| large | protoc | flatbuffers | 473.7 (451.9-767.5) | 800.3 (777.7-1854.3) | 465.0 (454.4-494.7) |
| large | protoc | capnp | 485.5 (469.1-541.1) | 801.6 (786.4-891.3) | 686.1 (509.4-1596.0) |
| large | protoc | thrift | 472.7 (467.6-821.8) | 868.2 (781.2-1026.2) | 471.4 (468.4-599.0) |
| large | protoc | ros | 801.6 (734.8-3311.7) | 1012.3 (998.3-1108.2) | 688.4 (677.0-728.5) |
| large | protoc | wire | 457.2 (445.3-476.6) | 782.2 (766.8-827.1) | 450.2 (437.0-468.4) |

## Seen while timing

The notes below are from an earlier check, not from the runs above.

The tree is the synthetic large tree of `scripts/bench/gen-large.sh`: 24 files
in four directories, one package each. The target is flatbuffers, `buf` is
1.76.0, and `buf.gen.yaml` is the one `time.sh` writes. It has no strategy
line, so `buf` uses its default: one plugin process per directory, all at the
same time, all on one `buffers.lock`.

New plugin, 40 runs warm and 40 cold ("warm" means one unmeasured run filled
the Context cache first; "cold" means the cache was emptied before every run):

- The lock left behind holds the entries of one package only: 630 entries,
  17238 lines, sha1 1d62dcabda38... in 78 runs and 7d80df088b2a... in 1 run.
  `strategy: all` gives all four packages: 2532 entries, sha1 7eff80539282...
  in 80 of 80 runs.
- 1 run of 80 failed with `Failure: plugin PATH/protoc-gen-buffers: parse
  buffers.lock: EOF` (PATH stands for the directory of the plugin binary).
- The generated files were the same in every successful run.

Old plugin v0.2.4, 5 runs on the same tree with the same `buf.gen.yaml`: exit
0 five times. The lock is 1d62dcabda38... in 4 runs (package `bench.p3` only)
and 7d80df088b2a... in 1 run (package `bench.p2` only, 17311 lines). The old
plugin was measured for the lock content and was not timed. The failure with
EOF was not seen in these 5 runs; 5 are too few to say it cannot happen, as Go
reads with `os.ReadFile` and writes with `os.WriteFile`, the same sequence.

So the old and the new plugin leave byte-identical locks, including the
variation.

Reading: each process gets the files of one directory, writes the ledger of
what it was given, and the last writer wins. The write is not atomic (kept from
Go on purpose, row L10 in `docs/differences.md`), so a reader can meet an empty
file. This was not measured with a tracer.

Meaning: this is behaviour of v0.2.4 that the port reproduces, not a
difference. Under `buf` with more than one proto directory, the lock is only
complete with `strategy: all` (which `scripts/same-output.sh` uses). `protoc`,
`kiln` and the `buffers` CLI give the plugin all files in one process.
Neither the old nor the new README says so. Possible decisions for the
maintainer, none taken, each a change of behaviour:

- say `strategy: all` in the README and `buf.gen.example.yaml`;
- make the write atomic;
- have the plugin keep entries of files it was not given.
