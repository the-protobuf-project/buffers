#!/bin/sh
# Records what a build of protoc-gen-buffers and buffers does, for every case.
#
#   record-baseline.sh OLD_BIN_DIR OUT_DIR
#
# OLD_BIN_DIR holds protoc-gen-buffers and buffers. OUT_DIR must not exist; it gets
# NAME/RUNID/{files,stderr,stdout,exit,lock.after} for each run of each case, and is
# moved into place only when every run is written. KILN names the kiln 0.4.4 binary;
# protoc and buf come from PATH. Exit 2 on a wrong call.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck disable=SC1091 # sourced helper; shellcheck checks it as an input of its own
. "$HERE/baseline/lib.sh"

[ $# -eq 2 ] || die "usage: record-baseline.sh OLD_BIN_DIR OUT_DIR"
dest=$2
[ ! -e "$dest" ] || die "refusing to overwrite $dest"
parent=$(dirname "$dest")
[ -d "$parent" ] || die "no such directory: $parent"
init_env "$1"
stage=$(mktemp -d "$parent/.baseline-out.XXXXXX") || die "cannot make a temp dir in $parent"
trap 'rm -rf "$stage" "$TMP"' EXIT
mkdir "$stage/r" || die "mkdir"
# shellcheck disable=SC2046
run_cases "$stage/r" $(all_cases)
mv "$stage/r" "$dest" || die "cannot move the recording to $dest"
echo "recorded $(find "$dest" -name exit | wc -l | tr -d ' ') runs into $dest"
