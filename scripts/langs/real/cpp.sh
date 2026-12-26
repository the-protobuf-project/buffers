#!/bin/sh
# Checks generated C++ against the real runtime headers (Homebrew): flatbuffers,
# capnp and thrift. Usage: sh cpp.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR
# Prints one line: VALUE<TAB>COMMAND OR REASON. Downloads nothing.
here=$(cd "$(dirname "$0")" && pwd)
target=$1 gen=$2 work=$4  # $3, TOOLS_DIR, is unused: the headers come from Homebrew
say() { printf '%s\t%s\n' "$1" "$2"; exit 0; }
[ $# -eq 4 ] || say "not run" "usage: cpp.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR"
case $target in
  ros | wire) say "not run" "schema only: the consuming build runs the code generator" ;;
esac
[ -d "$gen" ] || say "not run" "no generated directory"
command -v c++ >/dev/null 2>&1 || say "not run" "c++ is not installed"
prefix=${PREFIX_DIR:-$(brew --prefix 2>/dev/null || echo /opt/homebrew)}
mkdir -p "$work" || say "not run" "cannot create the work directory"
gen=$(cd "$gen" && pwd) work=$(cd "$work" && pwd)
log=$work/cpp-$target.log
: >"$log"
incs="-I $gen -I $prefix/include"
for d in $(find "$gen" -type d | sort); do incs="$incs -I $d"; done
cxx="c++ -std=c++17"

# fail_line: the first error line of the log.
fail_line() { grep -m1 -e 'error' "$log" | sed "s#$gen/##" | cut -c1-200; }

# each_unit GLOB MODE: compiles every match; MODE is -fsyntax-only or -c.
each_unit() {
  n=0
  for f in $(find "$gen" -type f -name "$1" | sort); do
    n=$((n + 1))
    # shellcheck disable=SC2086
    $cxx $2 -o /dev/null $incs -x c++ "$f" >>"$log" 2>&1 || return 1
  done
  [ "$n" -gt 0 ] || return 2
}

# result STATUS KIND CMD: prints the verdict of a step.
result() {
  case $1 in
    0) say "$2" "$3" ;;
    2) say "not run" "no file to check" ;;
    *) say "fails" "$3: $(fail_line)" ;;
  esac
}

case $target in
  flatbuffers)
    [ -d "$prefix/include/flatbuffers" ] || say "not run" "the flatbuffers headers are not in $prefix/include"
    cmd="c++ -std=c++17 -c per *_generated.h; c++ fb_main.cc; run"
    each_unit '*_generated.h' -c; st=$?
    [ $st -eq 0 ] || result $st compiled "$cmd"
    # shellcheck disable=SC2086
    $cxx -o "$work/fb_main" $incs "$here/cpp/fb_main.cc" >>"$log" 2>&1 || say "fails" "$cmd: $(fail_line)"
    "$work/fb_main" >>"$log" 2>&1 || say "fails" "$cmd: round trip exit $?"
    say "round trip" "$cmd" ;;
  capnp)
    [ -d "$prefix/include/capnp" ] || say "not run" "the capnp headers are not in $prefix/include"
    cmd="c++ -std=c++17 -c per *.capnp.c++; link capnp_main.cc with -lcapnp-rpc -lcapnp -lkj-async -lkj; run"
    each_unit '*.capnp.c++' -c; st=$?
    [ $st -eq 0 ] || result $st compiled "$cmd"
    objs=""
    for f in $(find "$gen" -type f -name '*.capnp.c++' | sort); do
      o=$work/capnp-$(basename "$f" .c++).$(printf %s "$f" | cksum | cut -d' ' -f1).o
      # shellcheck disable=SC2086
      $cxx -c -o "$o" $incs -x c++ "$f" >>"$log" 2>&1 || say "fails" "$cmd: $(fail_line)"
      objs="$objs $o"
    done
    # shellcheck disable=SC2086
    $cxx -o "$work/capnp_main" $incs "$here/cpp/capnp_main.cc" $objs -L "$prefix/lib" -lcapnp-rpc -lcapnp -lkj-async -lkj >>"$log" 2>&1 \
      || say "compiled" "c++ -std=c++17 -c per *.capnp.c++ (link failed: $(fail_line))"
    "$work/capnp_main" >>"$log" 2>&1 || say "fails" "$cmd: round trip exit $?"
    say "round trip" "$cmd" ;;
  thrift)
    [ -d "$prefix/include/thrift" ] || say "not run" "the thrift headers are not in $prefix/include"
    each_unit '*.cpp' -c; st=$?
    result $st compiled "c++ -std=c++17 -c per *.cpp" ;;
  *) say "not run" "no C++ check for target $target" ;;
esac
