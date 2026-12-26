#!/usr/bin/env bash
# Runs every language of every target through the new buffers and the v0.2.4
# one, checks what it can on this machine, and prints the table.
#
# Usage: sh scripts/languages.sh NEW_BIN_DIR OLD_BIN_DIR WORK_DIR [TOOLS_DIR]
#
# Needs KILN (the kiln the new buffers runs); KILN_PLUGIN_CACHE and
# KILN_LINT_CACHE default to directories below WORK_DIR. With TOOLS_DIR, a cell of
# C, C++, Kotlin, Swift, Dart, Rust, Go, Python or TypeScript is checked by
# scripts/langs/real/ against the real runtime, and nothing is downloaded. Without
# it those cells get the older checks (Go offline against GOMODCACHE, and typescript,
# which npm installs into WORK_DIR/node_modules).
set -uo pipefail

if [ -z "${BASH_VERSION:-}" ] || shopt -oq posix; then exec bash "$0" "$@"; fi
{ [ $# -eq 3 ] || [ $# -eq 4 ]; } || { sed -n '5p' "$0" >&2; exit 2; }
[ -n "${KILN:-}" ] || { echo "languages.sh: set KILN to the kiln binary" >&2; exit 2; }

here=$(cd "$(dirname "$0")" && pwd)
HERE=$here
root=$(dirname "$here")
TOOLS=""
if [ $# -eq 4 ]; then
  [ -d "$4" ] || { echo "languages.sh: TOOLS_DIR $4 is not a directory" >&2; exit 2; }
  TOOLS=$(cd "$4" && pwd)
fi
mkdir -p "$3"
WORK=$(cd "$3" && pwd)
NEW_BIN=$(cd "$1" && pwd)/buffers
OLD_BIN=$(cd "$2" && pwd)/buffers
DESCRIPTORS="$root/examples/descriptors.binpb"
RESULTS="$WORK/results.tsv"
LOG="$WORK/check.log"
export KILN WORK LOG DESCRIPTORS HERE TOOLS
export KILN_PLUGIN_CACHE="${KILN_PLUGIN_CACHE:-$WORK/cache/plugin}"
export KILN_LINT_CACHE="${KILN_LINT_CACHE:-$WORK/cache/lint}"
FLATC_VERSION=$(flatc --version | awk '{ print $NF }')
THRIFT_VERSION=$(thrift --version | awk '{ print $NF }')
export FLATC_VERSION THRIFT_VERSION

for f in cells run checks dispatch real report; do
  # shellcheck source=/dev/null
  . "$here/langs/$f.sh"
done

tools_env "$TOOLS"
echo

if [ -z "$TOOLS" ] && [ ! -x "$WORK/node_modules/.bin/tsc" ]; then
  npm install --no-audit --no-fund --prefix "$WORK" typescript >"$WORK/npm.log" 2>&1 || true
fi

VALUE=""
rm -rf "$WORK/cells"
: >"$RESULTS"
while read -r t l group; do
  cdir="$WORK/cells/$t/$(cell_dir_name "$l")"
  run_one "$NEW_BIN" "$cdir/new" "$t" "$l"
  run_one "$OLD_BIN" "$cdir/old" "$t" "$l"
  if same_runs "$cdir"; then same=yes; else same=no; fi
  same=$(same_label "$t" "$l" "$same" "$cdir")
  rc=$(cat "$cdir/new/rc")
  if [ "$rc" != 0 ]; then
    err=$(first_error "$cdir/new")
    [ -n "$err" ] || err=$(head -n1 "$cdir/new/err")
    if cmp -s "$cdir/new/rc" "$cdir/old/rc" && cmp -s "$cdir/new/err" "$cdir/old/err"; then VALUE="fails as v0.2.4 reports it ($err)"; else VALUE="fails ($err)"; fi
  else
    out=$(find "$cdir/new/generated" -maxdepth 1 -name "$t-*" 2>/dev/null | head -n1)
    cd "$cdir/new" || exit 1
    real_check "$t" "$l" "$cdir/new" || check_cell "$t" "$l" "${out#"$cdir"/new/}"
    cd "$WORK" || exit 1
    # A cell that differs from v0.2.4 and ran there too: what the same check says of v0.2.4.
    if [ "$same" != yes ] && [ "$(cat "$cdir/old/rc")" = 0 ]; then
      new_value=$VALUE
      real_check "$t" "$l" "$cdir/old" && echo "$VALUE" >"$cdir/old/value"
      VALUE=$new_value
    fi
  fi
  grp=$t
  disp=$l
  if [ "$group" = extra ]; then grp=extra; disp="$t $l"; fi
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$grp" "$disp" "$VALUE" "$same" "$t" "$l" >>"$RESULTS"
done < <(cell_list)

for t in flatbuffers capnp thrift ros wire; do print_table "$t" "$t"; done
print_table extra "Named by the README table, outside the lists"
print_counts
print_differences
print_limits
print_tools
