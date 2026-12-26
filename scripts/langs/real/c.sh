#!/bin/sh
# Checks flatcc headers against the real flatcc runtime. GENERATED_DIR holds the
# headers flatcc wrote (*_reader.h, *_builder.h, *_verifier.h); TOOLS_DIR holds
# flatcc/src with include/ and lib/libflatccrt.a.
# Usage: sh c.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR
# Prints one line: VALUE<TAB>COMMAND OR REASON. Downloads nothing.
here=$(cd "$(dirname "$0")" && pwd)
target=$1 gen=$2 tools=$3 work=$4
say() { printf '%s\t%s\n' "$1" "$2"; exit 0; }
[ $# -eq 4 ] || say "not run" "usage: c.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR"
case $target in
  flatbuffers) ;;
  thrift) pkg-config --exists thrift_c_glib 2>/dev/null || say "not run" "the Thrift GLib runtime is not on this machine" ;;
  ros | wire) say "not run" "schema only: the consuming build runs the code generator" ;;
  *) say "not run" "no C check for target $target" ;;
esac
[ "$target" = flatbuffers ] || say "not run" "no check is written for the Thrift GLib runtime"
[ -d "$gen" ] || say "not run" "no generated directory"
command -v cc >/dev/null 2>&1 || say "not run" "cc is not installed"
src=$tools/flatcc/src
[ -f "$src/include/flatcc/flatcc_builder.h" ] || say "not run" "flatcc headers are not in TOOLS_DIR"
[ -f "$src/lib/libflatccrt.a" ] || say "not run" "libflatccrt.a is not in TOOLS_DIR"
mkdir -p "$work" || say "not run" "cannot create the work directory"
gen=$(cd "$gen" && pwd) work=$(cd "$work" && pwd)
log=$work/c-flatbuffers.log
: >"$log"
n=0
# The flatbuffers_common_* headers are not standalone; schema headers include them.
for f in $(find "$gen" -type f -name '*.h' ! -name 'flatbuffers_common_*' | sort); do
  n=$((n + 1))
  cc -std=c11 -fsyntax-only -x c -I "$gen" -I "$src/include" "$f" >>"$log" 2>&1 \
    || say "fails" "cc -std=c11 -fsyntax-only $(basename "$f"): $(grep -m1 error "$log" | cut -c1-200)"
done
[ "$n" -gt 0 ] || say "not run" "no flatcc header in GENERATED_DIR"
cmd="cc -std=c11 per header; cc flatcc_main.c libflatccrt.a; run"
cc -std=c11 -o "$work/flatcc_main" -I "$gen" -I "$src/include" "$here/c/flatcc_main.c" "$src/lib/libflatccrt.a" >>"$log" 2>&1 \
  || say "fails" "$cmd: $(grep -m1 error "$log" | cut -c1-200)"
"$work/flatcc_main" >>"$log" 2>&1 || say "fails" "$cmd: round trip exit $?"
note=""
[ -f "$gen/sensors_reader.h" ] || note="; sensors.fbs is not among the headers (flatcc may refuse it)"
say "round trip" "$cmd$note"
