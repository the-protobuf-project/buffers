#!/bin/sh
# Checks the Python output of one target against its real runtime wheel.
# Usage: sh python.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR
# TARGET is flatbuffers, capnp or thrift. GENERATED_DIR is the generated/ directory
# of a cell. TOOLS_DIR/pip-flatbuffers, pip-pycapnp and pip-thrift hold the wheels
# (pip install --target); nothing is downloaded here. A wheel with a compiled part
# names its Python in the file name (cpython-314), and that Python runs the check.
# Prints one line: VALUE, a tab, then the command or the reason.

target=${1:-} gen=${2:-} tools=${3:-} work=${4:-}
here=$(cd "$(dirname "$0")" && pwd)

say() { printf '%s\t%s\n' "$1" "$2"; exit 0; }
[ $# -eq 4 ] || say "not run" "usage: python.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR"
tools=$(cd "$tools" 2>/dev/null && pwd) || say "not run" "TOOLS_DIR does not exist"
mkdir -p "$work" || say "not run" "cannot create $work"

case $target in
  flatbuffers) lib=pip-flatbuffers sub=flatbuffers-python prog=flatbuffers.py ;;
  capnp) lib=pip-pycapnp sub=capnp prog=capnp.py ;;
  thrift) lib=pip-thrift sub=thrift-py prog=thrift.py ;;
  *) say "not run" "no Python check is defined for $target" ;;
esac
[ -d "$tools/$lib" ] || say "not run" "$lib is not in TOOLS_DIR"
src=$gen
[ -d "$gen/$sub" ] && src=$gen/$sub
[ -d "$src" ] || say "not run" "no generated directory at $gen"
src=$(cd "$src" && pwd)

# The interpreter: the one the compiled part of the wheel was built for, else python3.
py=python3
so=$(find "$tools/$lib" -name '*.cpython-*.so' 2>/dev/null | head -n 1)
if [ -n "$so" ]; then
  tag=$(basename "$so" | sed 's/.*cpython-\([0-9]*\).*/\1/')
  py=python3.${tag#3}
  command -v "$py" >/dev/null 2>&1 || say "not run" "the $lib wheel needs $py, which is not on PATH"
fi
command -v "$py" >/dev/null 2>&1 || say "not run" "python3 is not on PATH"

log=$work/python-$target.log
cmd="$py -P -s python/$prog (PYTHONPATH: $lib, the generated directory)"
if ! (cd "$work" && PYTHONPATH="$tools/$lib:$src" PYTHONDONTWRITEBYTECODE=1 "$py" -P -s "$here/python/$prog" "$src") >"$log" 2>&1; then
  reason=$(grep -m1 -e 'Error\|failed\|exit\|differ' "$log" | cut -c1-220)
  [ -n "$reason" ] || reason=$(tail -n 1 "$log" | cut -c1-220)
  say "fails" "$cmd: $reason"
fi
if grep -q 'round trip ok' "$log"; then say "round trip" "$cmd"; fi
say "compiled" "$cmd"
