#!/bin/sh
# Runs every run of the given cases (default: all) with another build and compares
# the result with testdata/_baseline/expected: the set of files, each file below its
# header block, stderr, stdout, exit code and lock.after. A run that differs must be
# listed in testdata/accepted-differences.tsv, and a listed run must differ, exactly as
# its KIND allows (scripts/baseline/accepted.sh): every other difference fails, a listed
# run that no longer differs fails, and each accepted run is printed and counted.
#
#   diff-baseline.sh BIN_DIR [CASE...]
#
# Exit 0 when nothing else differs, 1 on any other difference, 2 on a wrong call.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck disable=SC1091 # sourced helpers; shellcheck checks them as inputs of their own
. "$HERE/baseline/lib.sh"
# shellcheck disable=SC1091 # as above
. "$HERE/baseline/compare.sh"
# shellcheck disable=SC1091 # as above
. "$HERE/baseline/accepted.sh"

[ $# -ge 1 ] || die "usage: diff-baseline.sh BIN_DIR [CASE...]"
bin=$1; shift
init_env "$bin"
ACC_TSV=$REPO/testdata/accepted-differences.tsv
[ -f "$ACC_TSV" ] || die "no $ACC_TSV"
trap 'rm -rf "$TMP"' EXIT
# shellcheck disable=SC2046 # case names are directory names without blanks; splitting is intended
if [ $# -eq 0 ]; then set -- $(all_cases); fi
acc_check_list
mkdir "$TMP/actual" || die "mkdir"
run_cases "$TMP/actual" "$@"
status=0
for c in "$@"; do
  compare_case "$c" "$TMP/actual" || status=1
done
if [ $status -eq 0 ]; then echo "baseline: no differences in $# case(s) besides $ACC_N accepted run(s)"; else echo "baseline: DIFFERENCES FOUND" >&2; fi
exit $status
