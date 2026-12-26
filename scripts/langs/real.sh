#!/usr/bin/env bash
# Wires the real checks (scripts/langs/real/LANG.sh) into the table. A cell of one
# of the nine languages (c, cpp, kotlin, swift, dart, rust, go, python, typescript)
# takes the line of the real script as its value, when TOOLS_DIR is given.

export VALUE

# tools_env TOOLS: sets what generation itself needs, from what TOOLS holds. Prints
# one line per thing it set, or one line saying that nothing was given.
tools_env() {
  local t=$1 d
  if [ -z "$t" ]; then
    echo "No TOOLS_DIR: the nine languages are checked as before, without their runtime libraries."
    return
  fi
  d=$t/flatcc/src/bin
  if [ -x "$d/flatcc" ]; then PATH="$d:$PATH"; echo "PATH gets TOOLS_DIR/flatcc/src/bin (flatcc, for --lang c)"; fi
  # Behind the system tools, so that the capnp that is installed stays the compiler.
  d=$t/capnp-prefix/bin
  if [ -x "$d/capnpc-java" ]; then
    PATH="$PATH:$d"
    export CAPNP_JAVA_PREFIX=$t/capnp-prefix
    echo "PATH ends with TOOLS_DIR/capnp-prefix/bin (capnpc-java) and CAPNP_JAVA_PREFIX=TOOLS_DIR/capnp-prefix"
  fi
  d=$t/npm-capnpc-ts/node_modules/.bin
  if [ -x "$d/capnpc-ts" ]; then PATH="$PATH:$d"; echo "PATH ends with TOOLS_DIR/npm-capnpc-ts/node_modules/.bin (capnpc-ts)"; fi
  export PATH
}

# real_script TARGET LANG: the name of the real check of a cell, or nothing.
real_script() {
  case "$2" in
    c) [ "$1" = flatbuffers ] && echo c ;;
    cpp | c++) echo cpp ;;
    kotlin | kotlin-kmp) echo kotlin ;;
    swift | dart | go) echo "$2" ;;
    rust | rs) echo rust ;;
    python | py) echo python ;;
    ts | typescript) echo typescript ;;
  esac
}

# real_check TARGET LANG RUNDIR: sets VALUE from the real script, for the output in
# RUNDIR/generated (RUNDIR is a cell's new/ or old/). Without TOOLS, or for a language
# outside the nine, it returns 1 and leaves VALUE alone.
real_check() {
  local t=$1 l=$2 run=$3 s gen line
  [ -n "$TOOLS" ] || return 1
  case "$t" in
    ros | wire)
      VALUE="not run (schema only: the consuming build runs the code generator)"
      return 0 ;;
  esac
  s=$(real_script "$t" "$l")
  [ -n "$s" ] || return 1
  gen=$run/generated
  case "$s" in
    c | cpp | kotlin | swift | dart)
      gen=$(find "$gen" -maxdepth 1 -type d -name "$t-*" | sort | head -n1)
      [ -n "$gen" ] || { VALUE="not run (the generator wrote no $l directory)"; return 0; } ;;
  esac
  line=$(sh "$HERE/langs/real/$s.sh" "$t" "$gen" "$TOOLS" "$WORK/real/$t/$(cell_dir_name "$l")/$(basename "$run")" \
    </dev/null 2>&1 | tail -n1)
  case "$line" in
    *$'\t'*) VALUE="${line%%$'\t'*} (${line#*$'\t'})" ;;
    *) VALUE="not run (the check printed no result: $line)" ;;
  esac
}

# thrift_lines DIR: every line of every .thrift file below DIR, sorted.
thrift_lines() { find "$1" -name '*.thrift' | sort | xargs cat | sort; }

# same_label TARGET LANG SAME CELLDIR: the "Same as v0.2.4" text of a cell. SAME is yes
# or no. "no: H16" is a thrift cell whose emitted .thrift holds the same lines as
# v0.2.4's in another order (the approved declaration order); "new (N1)" is
# FlatBuffers C, which v0.2.4 refuses.
same_label() {
  local c=$4
  [ "$3" = yes ] && { echo yes; return; }
  case "$1/$2" in
    flatbuffers/c) echo "new (N1)" ;;
    thrift/*)
      if [ -d "$c/old/generated/thrift" ] && [ -d "$c/new/generated/thrift" ] \
        && cmp -s <(thrift_lines "$c/old/generated/thrift") <(thrift_lines "$c/new/generated/thrift"); then
        echo "no: H16"
      else
        echo no
      fi ;;
    *) echo no ;;
  esac
}
