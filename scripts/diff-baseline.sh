#!/bin/sh
# Runs every run of the given cases (default: all) with another build and compares
# the result with testdata/_baseline/expected: the set of files, each file below its
# header block, stderr, stdout, exit code and lock.after. No allow-list.
#
#   diff-baseline.sh BIN_DIR [CASE...]
#
# Exit 0 when nothing differs, 1 on any difference, 2 on a wrong call.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck disable=SC1091 # sourced helpers; shellcheck checks them as inputs of their own
. "$HERE/baseline/lib.sh"
# shellcheck disable=SC1091 # as above
. "$HERE/baseline/compare.sh"

[ $# -ge 1 ] || die "usage: diff-baseline.sh BIN_DIR [CASE...]"
bin=$1; shift
init_env "$bin"
trap 'rm -rf "$TMP"' EXIT
# shellcheck disable=SC2046 # case names are directory names without blanks; splitting is intended
if [ $# -eq 0 ]; then set -- $(all_cases); fi
mkdir "$TMP/actual" || die "mkdir"
run_cases "$TMP/actual" "$@"
status=0
for c in "$@"; do
  compare_case "$c" "$TMP/actual" || status=1
done
if [ $status -eq 0 ]; then echo "baseline: no differences in $# case(s)"; else echo "baseline: DIFFERENCES FOUND" >&2; fi
exit $status
