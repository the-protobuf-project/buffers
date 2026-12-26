#!/usr/bin/env bash
# Prints the table, the differences from v0.2.4, the limits as printed, and the tools.

# print_table GROUP TITLE: one markdown table of the rows of RESULTS in GROUP.
print_table() {
  echo "### $2"
  echo
  echo "| Language | Value | Same as v0.2.4 |"
  echo "|---|---|---|"
  awk -F'\t' -v g="$1" '$1 == g { printf "| `%s` | %s | %s |\n", $2, $3, $4 }' "$RESULTS"
  echo
}

# print_counts: the cells of the five lists, by value and by target.
print_counts() {
  echo "### Counts (the five lists, extra cells left out)"
  echo
  echo "| Value | flatbuffers | capnp | thrift | ros | wire | all |"
  echo "|---|---|---|---|---|---|---|"
  for k in "compiled" "syntax-checked" "generated only" "not run" "fails as v0.2.4 reports it" "fails"; do
    awk -F'\t' -v k="$k" '
      $1 != "extra" && index($3, k " (") == 1 { n[$1]++; all++ }
      END {
        printf "| %s |", k
        split("flatbuffers capnp thrift ros wire", t, " ")
        for (i = 1; i <= 5; i++) printf " %d |", n[t[i]]
        printf " %d |\n", all
      }' "$RESULTS"
  done
  echo
}

# print_differences: both texts of every cell whose run differs from v0.2.4.
print_differences() {
  local same t l cdir n=0
  echo "### Differences from v0.2.4"
  echo
  while IFS=$'\t' read -r _ _ _ same t l; do
    [ "$same" = no ] || continue
    n=$((n + 1))
    cdir="$WORK/cells/$t/$(cell_dir_name "$l")"
    echo "Cell $t/$l, v0.2.4 (exit $(cat "$cdir/old/rc")):"
    echo
    sed 's/^/    /' "$cdir/old/err"
    echo
    echo "Cell $t/$l, new (exit $(cat "$cdir/new/rc")):"
    echo
    sed 's/^/    /' "$cdir/new/err"
    echo
  done <"$RESULTS"
  [ "$n" -gt 0 ] || { echo "None."; echo; }
}

# print_limits: the known limits, as the new tool prints them.
print_limits() {
  local spec t l cdir
  echo "### Known limits, as the new tool prints them"
  echo
  for spec in capnp/java capnp/kotlin capnp/ts capnp/python thrift/swift; do
    t=${spec%/*}
    l=${spec#*/}
    cdir="$WORK/cells/$t/$(cell_dir_name "$l")/new"
    echo "Cell $spec (exit $(cat "$cdir/rc")):"
    echo
    sed 's/^/    /' "$cdir/err"
    [ "$l" = python ] && grep -v '^capnp  *->' "$cdir/out" | sed 's/^/    /'
    echo
  done
}

# print_tools: the version of each tool and the machine.
print_tools() {
  echo "### Tools"
  echo
  echo "| Tool | Version |"
  echo "|---|---|"
  echo "| flatc | $FLATC_VERSION |"
  echo "| capnp | $(capnp --version | awk '{ print $NF }') |"
  echo "| thrift | $THRIFT_VERSION |"
  echo "| go | $(go version | awk '{ print $3 }') |"
  echo "| javac | $(javac -version 2>&1 | awk '{ print $2 }') |"
  echo "| swiftc | $(swiftc --version 2>&1 | head -n1 | sed 's/.*Swift version \([^ ]*\).*/\1/') |"
  echo "| rustc | $(rustc --version | awk '{ print $2 }') |"
  echo "| python3 | $(python3 --version | awk '{ print $2 }') |"
  echo "| ruby | $(ruby --version | awk '{ print $2 }') |"
  echo "| node | $(node --version) |"
  echo "| clang++ | $(clang++ --version | head -n1 | sed 's/.*version \([^ ]*\).*/\1/') |"
  echo "| luajit | $(luajit -v | awk '{ print $2 }') |"
  echo "| tsc | $("$WORK/node_modules/.bin/tsc" --version 2>/dev/null | awk '{ print $2 }') |"
  echo "| kiln | $("$KILN" --version | awk '{ print $2 }') |"
  echo "| machine | $(uname -sm) |"
  echo
}
