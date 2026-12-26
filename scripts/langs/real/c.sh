#!/bin/sh
# Checks the headers that "buffers generate --lang c" writes (flatcc's reader,
# builder and verifier headers) against the real flatcc runtime: every header is
# compiled with cc, then one Reading of sensors.fbs is built, verified and read
# back by a program linked with libflatccrt.a.
# Usage: sh c.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR
# GENERATED_DIR is the directory of the C output (generated/flatbuffers-c), or the
# generated/ directory of a cell that holds it. TOOLS_DIR holds flatcc/src with
# include/ and lib/libflatccrt.a. Prints one line: VALUE<TAB>COMMAND OR REASON.
# Downloads nothing.
here=$(cd "$(dirname "$0")" && pwd)
say() { printf '%s\t%s\n' "$1" "$2"; exit 0; }
[ $# -eq 4 ] || say "not run" "usage: c.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR"
target=$1 gen=$2 tools=$3 work=$4
case $target in
  flatbuffers) ;;
  thrift) say "not run" "no check is written for the Thrift GLib runtime" ;;
  ros | wire) say "not run" "schema only: the consuming build runs the code generator" ;;
  *) say "not run" "no C check for target $target" ;;
esac
[ -d "$gen" ] || say "not run" "no generated directory"
[ -d "$gen/flatbuffers-c" ] && gen=$gen/flatbuffers-c
command -v cc >/dev/null 2>&1 || say "not run" "cc is not installed"
src=$tools/flatcc/src
[ -f "$src/include/flatcc/flatcc_builder.h" ] || say "not run" "the flatcc headers are not in TOOLS_DIR"
[ -f "$src/lib/libflatccrt.a" ] || say "not run" "libflatccrt.a is not in TOOLS_DIR"
mkdir -p "$work" || say "not run" "cannot create the work directory"
gen=$(cd "$gen" && pwd) work=$(cd "$work" && pwd) src=$(cd "$src" && pwd)
log=$work/c-flatbuffers.log
list=$work/c-headers.txt
: >"$log"
# The flatbuffers_common_* headers are not standalone; every schema header includes them.
find "$gen" -type f ! -name 'flatbuffers_common_*' \( -name '*_reader.h' -o -name '*_builder.h' -o -name '*_verifier.h' \) | sort >"$list"
[ -s "$list" ] || say "not run" "no flatcc header in GENERATED_DIR"
n=0
while IFS= read -r f; do
  n=$((n + 1))
  cc -std=c11 -fsyntax-only -x c -I "$gen" -I "$src/include" "$f" >>"$log" 2>&1 \
    || say "fails" "cc -std=c11 -fsyntax-only ${f#"$gen"/}: $(grep -m1 error "$log" | cut -c1-200)"
done <"$list"
cmd="cc -std=c11 -fsyntax-only on $n headers; cc flatcc_main.c libflatccrt.a; run"
[ -f "$gen/sensors/v1/sensors_builder.h" ] \
  || say "compiled" "cc -std=c11 -fsyntax-only on $n headers; no sensors.fbs among them, so no round trip"
cc -std=c11 -o "$work/flatcc_main" -I "$gen" -I "$src/include" "$here/c/flatcc_main.c" \
  "$src/lib/libflatccrt.a" >>"$log" 2>&1 \
  || say "fails" "$cmd: $(grep -m1 error "$log" | cut -c1-200)"
"$work/flatcc_main" >>"$log" 2>&1 || say "fails" "$cmd: the round trip exited non-zero"
say "round trip" "$cmd"
