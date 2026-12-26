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
  larger or smaller tree. A message is `M<file>x<n>` and a method is
  `Get<file>`, `Update<file>` and so on, so every method name and every ROS
  message name is unique within its package.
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

## Machine, load and date

Measured on 2026-12-26 on an Apple silicon laptop with 14 cores and 36 GB of
memory, macOS 27.2.1, with kiln 0.4.4, buf 1.76.0 and protoc 37.0 (libprotoc).
The new plugin is the release build of `protoc-gen-buffers` (`cargo build
--release --locked -p protoc-gen-buffers`), 3862752 bytes. The load average
(1, 5 and 15 minutes) before the first run was 2.37, 2.77 and 4.73; at the end
of the examples runs it was 2.77, 2.90 and 4.52, and during the first large runs
3.15, 3.31 and 4.31. The large case was timed again on the same day, on a new tree
(see below): before the first run the load average was 3.00, 2.98 and 3.97, while
it ran it was between 2.21 and 4.11 (1 minute), and after the last run 2.78, 3.29
and 3.72. The machine was not idle: other programs were running, so the
spread (minimum and maximum) matters as much as the median.

## The two cases

| Case | Files | Messages | Lines |
| --- | --- | --- | --- |
| examples | 4 | 16 | 451 |
| large | 24 | 960 top-level (1728 with nested messages) | 30639 |

## What is measured and what is not

There is **no old-to-new comparison yet**. The Old column is "not measured":
the old Go plugin was not run, because the permission system of the session
that took these numbers refused timing runs of it. The maintainer runs the
commands below to fill that column. Nothing in the Old column is an estimate.

The New columns hold numbers from eleven measured runs per cell, as
`median (minimum-maximum)` in milliseconds.

**The large tree changed.** The first timing of the large case could not time
the `ros` target: the synthetic tree gave several services of one package a
method with the same name (`Get`), so the ROS target wrote `srv/Get.srv` twice
and the run was refused (`protoc-gen-buffers: the plugin wrote
bench_p0_msgs/srv/Get.srv twice`). That was a fault of the generator, not
something to time; the old plugin is refused on such input under `protoc` and
`kiln` too. `gen-large.sh` now makes method names unique within a package
(`Get0`, `Get2`, ...) and names messages `M<file>x<n>` instead of
`M<file>_<n>`, because the ROS target drops underscores and `M1_12` and `M11_2`
would both become `M112`. The tree has the same shape and size (24 files, 40
messages each, 30639 lines) and is the same on every call. All large cells below
come from the new tree and were measured again, all five targets under all three
hosts; the large numbers of the first timing are gone. The examples numbers
are unchanged: that case does not use `gen-large.sh`.

The `ros` target writes 4093 files for the large tree (the others write 24 or
2), so it is the slowest target under every host. Outliers are in the
spread: one cold `buf` flatbuffers run took 5818.8 ms.

## How to fill the Old column

Build the old binaries, then time them with the same case directories:

```sh
sh scripts/release/build-old.sh v0.2.4 OLD_BIN
sh scripts/bench/case-examples.sh DIR/examples
sh scripts/bench/gen-large.sh DIR/large
KILN=/path/to/kiln sh scripts/bench/time.sh OLD_BIN DIR/examples old > old-examples.tsv
KILN=/path/to/kiln sh scripts/bench/time.sh OLD_BIN DIR/large old > old-large.tsv
```

The new numbers came from:

```sh
cargo build --release --locked -p protoc-gen-buffers   # copy the binary to NEW_BIN
KILN=/path/to/kiln sh scripts/bench/time.sh NEW_BIN DIR/examples new > new-examples.tsv
KILN=/path/to/kiln sh scripts/bench/time.sh NEW_BIN DIR/large new > new-large.tsv
```

OLD_BIN and NEW_BIN each hold a `protoc-gen-buffers`. `buf` and `protoc` must
be on PATH. Whether the plugin has a cache is found by looking for
`KILN_PLUGIN_CACHE` in its binary; set `PLUGIN_CACHE=yes` or `no` to say it.

## Median times in milliseconds

Each cell is `median (minimum-maximum)`. For the `kiln` host the new tool has
one value, in the cold column; its warm column stays empty.

| Case | Host | Target | Old (no cache) | New cold | New warm |
| --- | --- | --- | --- | --- | --- |
| examples | kiln | flatbuffers | not measured | 33.1 (32.2-389.4) |  |
| examples | kiln | capnp | not measured | 33.6 (32.5-36.3) |  |
| examples | kiln | thrift | not measured | 32.7 (32.1-34.0) |  |
| examples | kiln | ros | not measured | 34.5 (33.2-35.3) |  |
| examples | kiln | wire | not measured | 33.0 (32.3-33.4) |  |
| examples | buf | flatbuffers | not measured | 55.7 (54.0-179.2) | 34.4 (34.0-37.0) |
| examples | buf | capnp | not measured | 57.4 (56.9-59.8) | 35.8 (35.2-37.1) |
| examples | buf | thrift | not measured | 55.4 (54.5-56.0) | 37.9 (35.7-39.6) |
| examples | buf | ros | not measured | 55.1 (53.7-59.1) | 35.2 (34.7-39.3) |
| examples | buf | wire | not measured | 56.9 (56.1-61.0) | 35.5 (34.8-36.1) |
| examples | protoc | flatbuffers | not measured | 106.0 (105.0-124.5) | 85.8 (85.0-87.5) |
| examples | protoc | capnp | not measured | 106.4 (105.4-108.9) | 85.2 (84.6-88.0) |
| examples | protoc | thrift | not measured | 112.3 (110.7-113.5) | 86.2 (85.9-89.5) |
| examples | protoc | ros | not measured | 106.5 (106.0-108.7) | 86.5 (85.8-88.8) |
| examples | protoc | wire | not measured | 106.6 (106.2-110.3) | 85.5 (84.1-86.5) |
| large | kiln | flatbuffers | not measured | 674.9 (671.1-691.5) |  |
| large | kiln | capnp | not measured | 683.7 (678.7-689.0) |  |
| large | kiln | thrift | not measured | 689.7 (683.6-704.4) |  |
| large | kiln | ros | not measured | 943.2 (921.1-1020.2) |  |
| large | kiln | wire | not measured | 680.8 (668.9-687.4) |  |
| large | buf | flatbuffers | not measured | 682.6 (677.0-5818.8) | 305.1 (302.6-313.0) |
| large | buf | capnp | not measured | 682.8 (668.4-691.4) | 303.5 (300.8-312.0) |
| large | buf | thrift | not measured | 679.9 (674.0-695.1) | 308.3 (304.7-311.9) |
| large | buf | ros | not measured | 831.7 (821.6-847.1) | 454.3 (446.5-570.6) |
| large | buf | wire | not measured | 675.0 (664.8-700.7) | 314.5 (307.3-318.2) |
| large | protoc | flatbuffers | not measured | 755.1 (750.2-1574.4) | 438.1 (436.7-443.3) |
| large | protoc | capnp | not measured | 759.8 (749.8-771.8) | 441.8 (439.7-453.5) |
| large | protoc | thrift | not measured | 764.7 (753.5-783.8) | 443.8 (442.0-447.0) |
| large | protoc | ros | not measured | 1002.9 (990.6-1014.9) | 688.0 (681.5-704.4) |
| large | protoc | wire | not measured | 745.3 (738.2-779.5) | 433.6 (425.8-441.6) |

## Seen while timing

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
