#!/bin/sh
# The comparison of two recorded runs for same-output.sh. Sourced, never run.
# Needs normalize from scripts/baseline/compare.sh, which strips the header
# block of every generated file and nothing else.

# compare_pair ID OLD_RESULT NEW_RESULT LABEL: prints one line. 0 when the two
# runs wrote the same files, the same buffers.lock, the same exit code, stdout
# and stderr; 2 (REORDERED) when the only difference is the order of the top-level
# declarations of .thrift files (row H16, scripts/baseline/accepted.sh); 1 otherwise,
# naming the parts that differ and keeping both trees.
compare_pair() {
  cp_id=$1; cp_old=$2; cp_new=$3
  cp_n=$TMP/n/$cp_id
  mkdir -p "$cp_n" "$TMP/diff" || die "mkdir"
  normalize "$cp_old" "$cp_n/old"
  normalize "$cp_new" "$cp_n/new"
  cp_parts=""
  for cp_p in files lock.after exit stderr stdout; do
    if [ ! -e "$cp_n/old/$cp_p" ] && [ ! -e "$cp_n/new/$cp_p" ]; then continue; fi
    if [ -d "$cp_n/old/$cp_p" ] || [ -d "$cp_n/new/$cp_p" ]; then
      diff -r "$cp_n/old/$cp_p" "$cp_n/new/$cp_p" >/dev/null 2>&1 || cp_parts="$cp_parts $cp_p"
    else
      cmp -s "$cp_n/old/$cp_p" "$cp_n/new/$cp_p" || cp_parts="$cp_parts $cp_p"
    fi
  done
  if [ -z "$cp_parts" ]; then
    echo "same       $4"
    return 0
  fi
  acc_classify "$cp_n/old" "$cp_n/new"
  if acc_kind_ok thrift-order "$cp_n/old" "$cp_n/new"; then
    echo "REORDERED (H16) $4"
    return 2
  fi
  (cd "$cp_n" && diff -r old new) >"$TMP/diff/$cp_id.diff" 2>&1 || true
  echo "DIFFERENT  $4 (${cp_parts# }): old=$cp_old new=$cp_new diff=$TMP/diff/$cp_id.diff"
  return 1
}
