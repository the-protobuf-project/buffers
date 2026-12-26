#!/bin/sh
# Runs an OLD and a NEW build of protoc-gen-buffers (and of the buffers CLI
# when both directories hold one) on the same proto trees and compares what
# they write. It proves a port on any tree, live; the recorded cases are
# proved by diff-baseline.sh.
#
#   same-output.sh OLD_BIN_DIR NEW_BIN_DIR [PROTO_ROOT...]
#
# Each BIN_DIR holds protoc-gen-buffers and, optionally, buffers. Default
# roots: examples/proto, every testdata/_baseline/cases/*/proto and every
# testdata/sameoutput/*/proto. For each
# root, each target (flatbuffers capnp thrift ros wire) and each host that is
# installed (protoc, buf, kiln, and cli when both directories hold buffers),
# both builds run in separate temp directories on the same copy of the root
# and of the buffers.lock state (a buffers.lock next to the root, else none),
# and these are compared: the generated files byte for byte below their
# header block, buffers.lock byte for byte, exit code, stdout, and stderr
# with the temp paths replaced. The only difference that is allowed is the order of
# the top-level declarations of .thrift files, and nothing else differing (accepted,
# row H16; the check is that of diff-baseline.sh's thrift-order): the line says
# REORDERED (H16) and has its own count. One line per comparison: same, REORDERED,
# or DIFFERENT with the paths of both results kept for reading.
#
# Environment: KILN is the kiln program (default: kiln on PATH); a kiln
# older than 0.4.4 is refused. A host that is not installed is named in the
# summary as not run.
#
# Exit codes: 0 all the same or REORDERED; 1 something differs; 2 usage or tool error.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck disable=SC1091 # sourced helpers; shellcheck checks them as inputs of their own
. "$HERE/baseline/lib.sh"
# shellcheck disable=SC1091 # as above
. "$HERE/baseline/compare.sh"
# shellcheck disable=SC1091 # as above
. "$HERE/sameoutput/env.sh"
# shellcheck disable=SC1091 # as above
. "$HERE/sameoutput/run.sh"
# shellcheck disable=SC1091 # as above
. "$HERE/sameoutput/diff.sh"
# shellcheck disable=SC1091 # as above
. "$HERE/baseline/accepted.sh"

die() { echo "same-output: $*" >&2; exit 2; }

[ $# -ge 2 ] || die "usage: same-output.sh OLD_BIN_DIR NEW_BIN_DIR [PROTO_ROOT...]"
OLD_BIN=$(cd "$1" 2>/dev/null && pwd -P) || die "no such directory: $1"
NEW_BIN=$(cd "$2" 2>/dev/null && pwd -P) || die "no such directory: $2"
shift 2
for b in "$OLD_BIN" "$NEW_BIN"; do
  [ -x "$b/protoc-gen-buffers" ] || die "$b/protoc-gen-buffers is not executable"
done
REPO=$(cd "$HERE/.." && pwd -P)
DATA=$REPO/testdata/_baseline
[ -d "$DATA/include" ] || die "no include directory in $DATA"
export LC_ALL=C TZ=UTC NO_COLOR=1 KILN_PLUGIN_CACHE=off

detect_hosts "$OLD_BIN" "$NEW_BIN"
[ -n "$HOSTS_RUN" ] || die "no host can run: $(echo "$NOT_RUN" | tr '\n' ' ')"
: "${KILN:=/nonexistent/kiln}"

TMP=$(mktemp -d "${TMPDIR:-/tmp}/same-output.XXXXXX") || die "cannot make a temp dir"
TMP=$(cd "$TMP" && pwd -P)
KEEP=0
trap '[ "$KEEP" = 1 ] || rm -rf "$TMP"' EXIT INT TERM

# The roots, one per line, as "ABSOLUTE<TAB>LABEL".
: >"$TMP/roots"
if [ $# -eq 0 ]; then
  [ -d "$REPO/examples/proto" ] && printf '%s\t%s\n' "$REPO/examples/proto" "examples/proto" >>"$TMP/roots"
  for d in "$DATA"/cases/*/proto; do
    [ -d "$d" ] && printf '%s\t%s\n' "$d" "testdata/_baseline/${d#"$DATA/"}" >>"$TMP/roots"
  done
  for d in "$REPO"/testdata/sameoutput/*/proto; do
    [ -d "$d" ] && printf '%s\t%s\n' "$d" "testdata/sameoutput/${d#"$REPO/testdata/sameoutput/"}" >>"$TMP/roots"
  done
else
  for r in "$@"; do
    abs=$(cd "$r" 2>/dev/null && pwd -P) || die "no such proto root: $r"
    printf '%s\t%s\n' "$abs" "$r" >>"$TMP/roots"
  done
fi
[ -s "$TMP/roots" ] || die "no proto roots"

total=0; same=0; differ=0; reordered=0; n=0
while IFS="	" read -r abs label; do
  for target in flatbuffers capnp thrift ros wire; do
    for host in $HOSTS_RUN; do
      n=$((n + 1)); id=$n
      run_side "$OLD_BIN" "$abs" "$target" "$host" "$TMP/res/$id/old"
      run_side "$NEW_BIN" "$abs" "$target" "$host" "$TMP/res/$id/new"
      total=$((total + 1))
      rc=0
      compare_pair "$id" "$TMP/res/$id/old" "$TMP/res/$id/new" "$label $target $host" || rc=$?
      case $rc in
        0) same=$((same + 1)) ;;
        2) reordered=$((reordered + 1)) ;;
        *) differ=$((differ + 1)); KEEP=1 ;;
      esac
    done
  done
done <"$TMP/roots"

echo "summary: $total comparisons, $same same, $reordered REORDERED (H16), $differ DIFFERENT"
echo "hosts run: $HOSTS_RUN"
if [ -n "$NOT_RUN" ]; then echo "not run:"; printf '%s' "$NOT_RUN" | sed 's/^/  /'; else echo "not run: none"; fi
if [ "$differ" -gt 0 ]; then echo "results kept in $TMP"; exit 1; fi
exit 0
