#!/bin/sh
# case-examples.sh: makes a case directory for time.sh from the repository's
# own example, examples/proto, with the buffers.v1 and google/api includes the
# baseline cases use.
#
#   case-examples.sh OUT_DIR
#
# OUT_DIR must not exist. It gets proto/ and inc/. Exit 2 on a wrong call.
set -eu
die() { echo "case-examples: $*" >&2; exit 2; }
[ $# -eq 1 ] || die "usage: case-examples.sh OUT_DIR"
out=$1
[ ! -e "$out" ] || die "refusing to overwrite $out"
repo=$(cd "$(dirname "$0")/../.." && pwd -P)
[ -d "$repo/examples/proto" ] || die "no examples/proto in $repo"
[ -d "$repo/testdata/_baseline/include" ] || die "no testdata/_baseline/include in $repo"
mkdir -p "$out" || die "cannot make $out"
cp -R "$repo/examples/proto" "$out/proto" || die "copy examples/proto"
cp -R "$repo/testdata/_baseline/include" "$out/inc" || die "copy include"
echo "case-examples: $(find "$out/proto" -name '*.proto' | wc -l | tr -d ' ') files in $out"
