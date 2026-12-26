#!/bin/sh
# Builds the v0.2.4 Go binaries (or any tag that has the two main packages) the
# way testdata/_baseline/PROVENANCE says the baseline was built:
# go build -buildvcs=false, so the banner version is "dev".
#
#   build-old.sh TAG OUT_DIR
#
# Reads TAG with git archive, so the working tree is not touched. Writes
# OUT_DIR/protoc-gen-buffers and OUT_DIR/buffers. Needs go (1.27.5 for the
# baseline) and git. Exit 0 on success, 2 on a wrong call.
set -eu

[ $# -eq 2 ] || { echo "usage: build-old.sh TAG OUT_DIR" >&2; exit 2; }
tag=$1
root=$(git rev-parse --show-toplevel)
mkdir -p "$2"
out=$(cd "$2" && pwd -P)
src=$(mktemp -d)
trap 'rm -rf "$src"' EXIT INT TERM

git -C "$root" archive "$tag" | tar -x -C "$src"
cd "$src"
go build -buildvcs=false -o "$out/protoc-gen-buffers" ./plugin/cmd/protoc-gen-buffers
go build -buildvcs=false -o "$out/buffers" ./plugin/cmd/buffers
"$out/buffers" --version
