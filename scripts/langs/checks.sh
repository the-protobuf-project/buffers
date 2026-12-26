#!/usr/bin/env bash
# What can be checked on this machine for one cell. check_cell sets VALUE to
# "compiled (...)", "syntax-checked (...)" or "generated only (...)".

export VALUE
PREFIX_DIR=${PREFIX_DIR:-/opt/homebrew}
INC="$PREFIX_DIR/include"

# each_file DIR GLOB CMD...: runs CMD on every matching file; fails on the first
# failure, and with status 2 when there is no such file.
each_file() {
  local dir=$1 pat=$2 f n=0
  shift 2
  while IFS= read -r f; do
    n=$((n + 1))
    "$@" "$f" >"$LOG" 2>&1 || return 1
  done < <(find "$dir" -type f -name "$pat" | sort)
  [ "$n" -gt 0 ] || return 2
}

# verdict KIND LABEL STATUS: turns a status into VALUE.
verdict() {
  case $3 in
    0) VALUE="$1 ($2)" ;;
    2) VALUE="generated only (no file to check for $2)" ;;
    *) VALUE="generated only (the check failed, $2: $(grep -m1 -e 'error' "$LOG" | cut -c1-140))" ;;
  esac
}

# gen_only TOOL WHY: generated only, naming the tool that is not on this machine.
gen_only() {
  if command -v "$1" >/dev/null 2>&1; then
    VALUE="not run ($1 is installed but this script has no check for it)"
  else
    VALUE="generated only ($2)"
  fi
}

lj() { luajit -bl "$1" >/dev/null; }
rf() { rustfmt --edition 2021 --emit stdout "$1" >/dev/null; }
xmlok() { python3 -I -c 'import sys,xml.etree.ElementTree as T;T.parse(sys.argv[1])' "$1"; }
pyc() { python3 -I -m py_compile "$1"; }

# syntax KIND LABEL DIR GLOB CMD...
syntax() {
  local kind=$1 label=$2 dir=$3 pat=$4 st
  shift 4
  each_file "$dir" "$pat" "$@"
  st=$?
  verdict "$kind" "$label" "$st"
}

# cxx DIR GLOB RUNTIME_DIR MODE: MODE src compiles every match, hdr only parses it.
cxx() {
  local flags=(-fsyntax-only) kind=syntax-checked label="clang++ -std=c++17 -fsyntax-only" x
  local inc=(-I "$INC")
  if [ ! -d "$INC/$3" ]; then VALUE="generated only (the $3 headers are not on this machine)"; return; fi
  if [ "$4" = src ]; then flags=(-c -o /dev/null); kind=compiled; label="clang++ -std=c++17 -c"; fi
  while IFS= read -r x; do inc+=(-I "$x"); done < <(find "$1" -type d | sort)
  syntax "$kind" "$label" "$1" "$2" clang++ -std=c++17 "${flags[@]}" -x c++ "${inc[@]}"
}

# gobuild MODULE REQUIRE DIR: go build over generated Go, offline.
gobuild() {
  local dir=$3 st
  if [ ! -d "$(go env GOMODCACHE)/cache/download/$(echo "$2" | cut -d' ' -f1)/@v" ]; then
    VALUE="generated only (runtime module not in the cache)"
    return
  fi
  printf 'module %s\n\ngo 1.27\n\nrequire %s\n' "$1" "$2" >"$dir/go.mod"
  (cd "$dir" && GOPROXY=off GOFLAGS=-mod=mod GOSUMDB=off GOTOOLCHAIN=local go build ./...) >"$LOG" 2>&1
  st=$?
  verdict compiled "go build ./..." "$st"
}
