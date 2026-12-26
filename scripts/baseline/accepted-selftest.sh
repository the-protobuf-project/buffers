#!/bin/sh
# Self-test of scripts/baseline/accepted.sh on small fabricated runs: an unlisted difference
# fails, a listed run that is equal fails, a listed run that differs in more than its KIND
# allows fails (for each KIND), and a listed run that differs as its KIND allows passes and
# is printed. Run: sh scripts/baseline/accepted-selftest.sh   (exit 0 when every case holds)
set -u
HERE=$(cd "$(dirname "$0")" && pwd -P)
die() { echo "selftest: $*" >&2; exit 2; }
# shellcheck disable=SC1091 # sourced; shellcheck checks it as an input of its own
. "$HERE/accepted.sh"
TMP=$(mktemp -d "${TMPDIR:-/tmp}/accepted-selftest.XXXXXX") || die "mktemp"
trap 'rm -rf "$TMP"' EXIT
ACC_TSV=$TMP/list.tsv
{
  for k in stdout stderr thrift-order added-lines; do printf 't/%s\t%s\tX1\n' "$k" "$k"; done
  printf 't/bogus\tweird\tX1\n'
} >"$ACC_TSV"

pass=0; fail=0
# mk NAME: a fresh run tree at $TMP/NAME with exit, stdout, stderr and two files.
mk() {
  d=$TMP/$1; rm -rf "$d"; mkdir -p "$d/files"
  echo 0 >"$d/exit"; printf 'a\nb\n' >"$d/stdout"; echo err >"$d/stderr"
  printf 'namespace * p\n\nstruct A {\n}\n\nstruct B {\n  1: A a\n}\n' >"$d/files/x.thrift"
  printf 'x\n' >"$d/files/y.txt"
}
# expect NAME WANT TEXT [GREP]: judge the trees old and new as run NAME; WANT is ok or fail,
# and the output must contain GREP when it is given.
expect() {
  out=$(judge_run "$1" "$TMP/old" "$TMP/new" 2>&1); rc=$?
  want=0; [ "$2" = fail ] && want=1
  if [ "$rc" = "$want" ] && { [ -z "${4:-}" ] || printf '%s' "$out" | grep -q "$4"; }; then
    pass=$((pass + 1)); echo "ok   $3"
  else
    fail=$((fail + 1)); echo "FAIL $3 (exit $rc): $out"
  fi
}
# pair: old and new equal, then the caller changes new.
pair() { mk old; mk new; }

pair; expect t/none ok "unlisted and equal passes"
pair; echo c >>"$TMP/new/stdout"; expect t/none fail "unlisted difference fails" "== run"
for k in stdout stderr thrift-order added-lines; do
  pair; expect "t/$k" fail "listed $k and equal fails" "listed as accepted but equal"
done
pair; printf 'b\na\n' >"$TMP/new/stdout"; expect t/stdout ok "stdout: only stdout passes" "accepted (stdout, X1): t/stdout"
pair; echo 1 >"$TMP/new/exit"; echo c >>"$TMP/new/stdout"; expect t/stdout fail "stdout: and another exit code fails" "listed as stdout"
pair; echo c >>"$TMP/new/stdout"; echo e >>"$TMP/new/stderr"; expect t/stdout fail "stdout: and stderr fails"
pair; echo c >>"$TMP/new/stdout"; echo z >"$TMP/new/files/y.txt"; expect t/stdout fail "stdout: and a file fails"
pair; echo c >>"$TMP/new/stdout"; echo z >"$TMP/new/files/z.txt"; expect t/stdout fail "stdout: and another set of files fails" "set of files"
pair; echo more >>"$TMP/new/stderr"; expect t/stderr ok "stderr: only stderr passes" "accepted (stderr, X1)"
pair; echo more >>"$TMP/new/stderr"; echo c >>"$TMP/new/stdout"; expect t/stderr fail "stderr: and stdout fails"
pair; echo more >>"$TMP/new/stderr"; echo 3 >"$TMP/new/lock.after"; expect t/stderr fail "stderr: and a lock.after fails"
printf 'namespace * p\n\nstruct B {\n  1: A a\n}\n\nstruct A {\n}\n' >"$TMP/reordered"
pair; cp "$TMP/reordered" "$TMP/new/files/x.thrift"; expect t/thrift-order ok "thrift-order: reordered declarations pass" "accepted (thrift-order, X1)"
pair; cp "$TMP/reordered" "$TMP/new/files/x.thrift"; echo c >>"$TMP/new/stdout"; expect t/thrift-order fail "thrift-order: and stdout fails"
pair; cp "$TMP/reordered" "$TMP/new/files/x.thrift"; echo 1 >"$TMP/new/exit"; expect t/thrift-order fail "thrift-order: and exit code fails"
pair; cp "$TMP/reordered" "$TMP/new/files/x.thrift"; echo z >"$TMP/new/files/y.txt"; expect t/thrift-order fail "thrift-order: and another file fails" "more than .thrift"
pair; sed 's/^namespace \* p/namespace * q/' "$TMP/reordered" >"$TMP/new/files/x.thrift"; expect t/thrift-order fail "thrift-order: another namespace fails" "header lines"
pair; sed 's/1: A a/2: A a/' "$TMP/reordered" >"$TMP/new/files/x.thrift"; expect t/thrift-order fail "thrift-order: a changed declaration fails" "not only their order"
pair; printf '\n\n' >>"$TMP/new/files/x.thrift"; expect t/thrift-order fail "thrift-order: only blank lines differ fails" "same order"
pair; cp "$TMP/reordered" "$TMP/new/files/x.thrift"; rm "$TMP/new/files/y.txt"; expect t/thrift-order fail "thrift-order: and a missing file fails" "set of files"
pair; printf 'a\nnew\nb\nlast\n' >"$TMP/new/stdout"; expect t/added-lines ok "added-lines: added lines pass" "accepted (added-lines, X1)"
pair; printf 'a\nnew\n' >"$TMP/new/stdout"; expect t/added-lines fail "added-lines: a lost line fails" "lost or changed"
pair; printf 'b\na\nc\n' >"$TMP/new/stdout"; expect t/added-lines fail "added-lines: a reordered line fails" "lost or changed"
pair; printf 'a\nx\nb\n' >"$TMP/new/stdout"; echo e >>"$TMP/new/stderr"; expect t/added-lines fail "added-lines: and stderr fails"
pair; printf 'a\nx\nb\n' >"$TMP/new/stdout"; echo 2 >"$TMP/new/exit"; expect t/added-lines fail "added-lines: and exit code fails"
pair; rm -rf "$TMP/new"; expect t/stdout fail "a run missing on one side fails" "missing"
if (acc_check_list) >/dev/null 2>&1; then fail=$((fail + 1)); echo "FAIL an unknown KIND is refused"; else pass=$((pass + 1)); echo "ok   an unknown KIND is refused"; fi

echo "selftest: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
