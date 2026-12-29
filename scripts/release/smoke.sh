#!/bin/sh
# Runs a built buffers over the example descriptor set, for every target and no
# language, and compares the schema and the lock with examples/generated. The header
# lines that name the program version and the compiler are not compared, nor the Go lines
# of Cap'n Proto, which are written only when Go is one of the languages.
#
#   smoke.sh BUFFERS_PROGRAM
#
# kiln must be on PATH and KILN is unset, so that the search of PATH is tested too: on
# Windows the file is kiln.exe. Exit 0 when all is equal, 1 when not, 2 on a wrong call.
set -eu

[ $# -eq 1 ] && [ -f "$1" ] || { echo "usage: smoke.sh BUFFERS_PROGRAM" >&2; exit 2; }
bin=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
cd "$(dirname "$0")/../.."
unset KILN
tmp=smoke-out
rm -rf "$tmp"
mkdir "$tmp"
trap 'rm -rf "$tmp"' EXIT INT TERM

cp examples/descriptors.binpb "$tmp/"
{
  printf 'version: v1\nproto:\n  descriptor_set: descriptors.binpb\n'
  printf 'out: generated\nlock: generated/buffers.lock\nstrict: ordinal:error\ngenerate:\n'
  for t in flatbuffers capnp thrift ros wire nanopb; do printf '  - target: %s\n' "$t"; done
} > "$tmp/buffers.yaml"

"$bin" generate --config "$tmp/buffers.yaml"
diff -r -x _lang -I 'protoc-gen-buffers ' -I 'protoc  *' -I '^using Go = ' -I '^[$]Go[.]' "$tmp/generated" examples/generated
echo "smoke: the examples are as committed"
