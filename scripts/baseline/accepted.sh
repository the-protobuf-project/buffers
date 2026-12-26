#!/bin/sh
# The accepted-differences check of diff-baseline.sh and same-output.sh. Sourced, never run.
# Needs die, and TMP (a scratch directory). The list is testdata/accepted-differences.tsv
# (ACC_TSV overrides it): RUN, KIND, ROW per line, separated by tabs.
#
# KIND says what may differ in a run; the set of files, the exit code and everything
# else must equal the recording:
#   stdout, stderr  only that stream differs.
#   thrift-order    only .thrift files differ, each with the same header lines and the
#                   same top-level declarations in another order (decls.rs of
#                   crates/buffers-core/tests/thrift_baseline does the same check).
#   added-lines     only stdout differs, by added lines: the recorded one is a
#                   subsequence of the new one.

ACC_N=0

# acc_lookup RUN: "KIND ROW" of a listed run, nothing when it is not listed.
acc_lookup() {
  awk -F '\t' -v r="$1" '$0 !~ /^#/ && $1 == r { print $2 " " $3; exit }' "${ACC_TSV:?}"
}

# acc_check_list: the list has only known kinds.
acc_check_list() {
  bad=$(awk -F '\t' '$0 !~ /^#/ && NF > 0 && $2 !~ /^(stdout|stderr|thrift-order|added-lines)$/ { print $1 " " $2 }' "${ACC_TSV:?}")
  [ -z "$bad" ] || die "unknown KIND in $ACC_TSV: $bad"
}

# acc_classify OLD NEW: ACC_SET is 1 when the two trees hold different paths, ACC_DIFFS
# the files, relative, whose bytes differ (one per line).
acc_classify() {
  ACC_SET=0
  mkdir -p "$TMP/acc" || die "mkdir"
  (cd "$1" && find . | sort) >"$TMP/acc/a" || die "find $1"
  (cd "$2" && find . | sort) >"$TMP/acc/b" || die "find $2"
  cmp -s "$TMP/acc/a" "$TMP/acc/b" || ACC_SET=1
  comm -12 "$TMP/acc/a" "$TMP/acc/b" >"$TMP/acc/c" || die "comm"
  : >"$TMP/acc/d"
  while IFS= read -r f; do
    if [ -f "$1/$f" ] && [ -f "$2/$f" ] && ! cmp -s "$1/$f" "$2/$f"; then echo "${f#./}" >>"$TMP/acc/d"; fi
  done <"$TMP/acc/c"
  ACC_DIFFS=$(cat "$TMP/acc/d")
}

# thrift_split FILE PREFIX: PREFIX.head holds the leading namespace, include and blank
# lines; PREFIX.decls one line per declaration (its lines joined by ^A), in file order.
thrift_split() {
  awk -v h="$2.head" -v d="$2.decls" '
    BEGIN { printf "" > h; printf "" > d; inhead = 1; n = 0; cur = "" }
    inhead && ($0 == "" || index($0, "namespace ") == 1 || index($0, "include ") == 1) { print > h; next }
    { inhead = 0 }
    n == 0 && $0 == "" { next }
    { cur = (n++ ? cur "\001" : "") $0 }
    $0 == "}" { print cur > d; cur = ""; n = 0 }
    END { if (n > 0) print cur > d }
  ' "$1"
}

# thrift_reordered OLD NEW NAME: 0 when the files differ only in the order of their declarations.
thrift_reordered() {
  thrift_split "$1" "$TMP/acc/o" || return 1
  thrift_split "$2" "$TMP/acc/n" || return 1
  cmp -s "$TMP/acc/o.head" "$TMP/acc/n.head" || { ACC_WHY="the header lines of $3 differ"; return 1; }
  sort "$TMP/acc/o.decls" >"$TMP/acc/o.s"; sort "$TMP/acc/n.decls" >"$TMP/acc/n.s"
  cmp -s "$TMP/acc/o.s" "$TMP/acc/n.s" || { ACC_WHY="the declarations of $3 differ, not only their order"; return 1; }
  ! cmp -s "$TMP/acc/o.decls" "$TMP/acc/n.decls" || { ACC_WHY="$3 has the same declarations in the same order"; return 1; }
}

# acc_subsequence OLD NEW: 0 when every line of OLD is in NEW, in order.
acc_subsequence() {
  awk 'NR == FNR { o[++n] = $0; next } i < n && $0 == o[i + 1] { i++ } END { exit !(i == n) }' "$1" "$2"
}

# acc_kind_ok KIND OLD NEW: after acc_classify; 0 when the differences are what KIND allows,
# otherwise 1 and ACC_WHY says what is more.
acc_kind_ok() {
  ACC_WHY=
  if [ "$ACC_SET" != 0 ]; then ACC_WHY="the set of files differs"; return 1; fi
  case $1 in
    stdout|stderr)
      [ "$ACC_DIFFS" = "$1" ] || { ACC_WHY="more than $1 differs ($(echo "$ACC_DIFFS" | tr "\n" " "))"; return 1; } ;;
    added-lines)
      [ "$ACC_DIFFS" = stdout ] || { ACC_WHY="more than stdout differs ($(echo "$ACC_DIFFS" | tr "\n" " "))"; return 1; }
      acc_subsequence "$2/stdout" "$3/stdout" || { ACC_WHY="stdout lost or changed a line"; return 1; } ;;
    thrift-order)
      [ -n "$ACC_DIFFS" ] || { ACC_WHY="nothing differs"; return 1; }
      for f in $ACC_DIFFS; do
        case $f in files/*.thrift) ;; *) ACC_WHY="more than .thrift files differ ($f)"; return 1 ;; esac
        thrift_reordered "$2/$f" "$3/$f" "$f" || return 1
      done ;;
  esac
  return 0
}

# judge_run LABEL OLD NEW: LABEL is case/run, OLD and NEW the two trees of the run (headers
# stripped). Prints what is wrong, or "accepted (KIND, ROW): LABEL". 0 when fine.
judge_run() {
  jr_entry=$(acc_lookup "$1")
  if [ ! -d "$2" ] || [ ! -d "$3" ]; then echo "run $1: missing on one side"; return 1; fi
  acc_classify "$2" "$3"
  if [ "$ACC_SET" = 0 ] && [ -z "$ACC_DIFFS" ]; then
    [ -z "$jr_entry" ] || { echo "run $1: listed as accepted but equal: remove the line"; return 1; }
    return 0
  fi
  if [ -z "$jr_entry" ]; then
    echo "== run $1 =="
    diff -r "$2" "$3" | sed "s|${ACC_STRIP:-@@}||g"
    return 1
  fi
  jr_kind=${jr_entry% *}
  if acc_kind_ok "$jr_kind" "$2" "$3"; then
    echo "accepted ($jr_kind, ${jr_entry#* }): $1"
    ACC_N=$((ACC_N + 1))
    return 0
  fi
  echo "run $1: listed as $jr_kind but $ACC_WHY"
  diff -r "$2" "$3" | sed "s|${ACC_STRIP:-@@}||g"
  return 1
}
