#!/usr/bin/env bash
# Reports the house rules this repository holds itself to.
#
# For the Rust code (crates/):
#   1. no file over 200 lines (scripts/check-lines.sh, all file kinds)
#   2. no unsafe block, fn, impl or trait
#   3. no .unwrap( or .expect( outside test code
#   4. every pub fn, struct, enum, trait, type, const, static, mod and union
#      has a /// or //! doc comment directly above it (attributes may sit between)
#
# Checked here because no linter enforces the first, and the others are read
# without a build.
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root" || exit 1

status=0

# Rust source files: tracked or untracked-not-ignored, generated prost code out.
rust_files() {
  git ls-files --cached --others --exclude-standard -- 'crates/*.rs' | sort -u
}

# awk program: mode=unwrap lists .unwrap( and .expect( lines, mode=doc lists
# undocumented pub items; lines inside a #[cfg(test)] block are skipped.
# shellcheck disable=SC2016
rust_awk='
function depth_of(s,  o, c, t) { t = s; o = gsub(/\{/, "", t); c = gsub(/\}/, "", t); return o - c }
FNR == 1 { pend = 0; skip = 0; depth = 0; prev = "" }
{
  line = $0
  if (skip) { depth += depth_of(line); if (depth <= 0) skip = 0; next }
  if (pend) {
    if (line ~ /^[ \t]*#\[/) next
    pend = 0
    if (line ~ /\{/) { depth = depth_of(line); if (depth > 0) skip = 1 }
    next
  }
  if (line ~ /^[ \t]*#\[cfg\(test\)\]/) { pend = 1; next }
  if (line ~ /^[ \t]*\/\//  && line !~ /^[ \t]*\/\/[\/!]/) next
  if (mode == "unwrap" && line ~ /\.(unwrap|expect)\(/ && line !~ /^[ \t]*\/\/[\/!]/)
    printf "  %s:%d: %s\n", FILENAME, FNR, line
  if (mode == "doc" && line ~ /^[ \t]*pub[ \t]+((async|const|unsafe|extern([ \t]+"[^"]*")?)[ \t]+)*(fn|struct|enum|trait|type|const|static|mod|union)[ \t]/) {
    if (!(docprev ~ /^[ \t]*(\/\/\/|\/\/!|#\[doc)/ || docprev ~ /\*\/[ \t]*$/))
      printf "  %s:%d: %s\n", FILENAME, FNR, line
  }
  if (line !~ /^[ \t]*#\[/ && line !~ /^[ \t]*\]/) docprev = line
}'

# Runs a tool over files, keeping stdout in $out and stderr on screen. Fails the
# audit when the tool's status is above $2 (grep: 1 means no match, awk: 0 only).
# Usage: tool_ok LABEL MAXRC; call it right after capturing $? as rc.
tool_ok() {
  if [ "$rc" -gt "$2" ]; then
    echo "  audit error: $1 exited with status $rc"
    status=1
    return 1
  fi
}

# Prints $out indented as findings, or "none"; findings fail the audit.
report() {
  if [ -n "$out" ]; then printf '%s\n' "$out"; status=1; else echo "  none"; fi
}

echo
echo "==> rust: files over 200 lines"
if [ ! -d crates ]; then
  echo "  crates/ does not exist yet: rust checks skipped"
else
  out="$(bash scripts/check-lines.sh)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    printf '%s\n' "$out" | sed 's/^/  /'
    echo "  check-lines.sh exited with status $rc"
    status=1
  else
    echo "  none"
  fi

  all="$(rust_files)" || { echo "  audit error: git ls-files failed"; status=1; all=""; }
  # rs_code drops test files (tests/, tests.rs, *_test.rs).
  rs_all=(); rs_code=()
  while IFS= read -r file; do
    [ -n "$file" ] || continue
    [ -f "$file" ] || continue
    rs_all+=("$file")
    case "$file" in */tests/* | */tests.rs | *_test.rs) ;; *) rs_code+=("$file") ;; esac
  done <<EOF
$all
EOF

  echo
  echo "==> rust: unsafe"
  out=""
  if [ "${#rs_all[@]}" -gt 0 ]; then
    out="$(grep -nE '\bunsafe[[:space:]]+(\{|impl|fn|trait|extern)|\bunsafe\{' "${rs_all[@]}")"
    rc=$?
    if tool_ok grep 1 && [ -n "$out" ]; then
      out="$(printf '%s\n' "$out" | grep -vE '^[^:]+:[0-9]+:[[:space:]]*//' | sed 's/^/  /')"
    else out=""; fi
  fi
  report

  for mode in unwrap doc; do
    echo
    if [ "$mode" = unwrap ]; then echo "==> rust: unwrap or expect outside tests"
    else echo "==> rust: pub items without a doc comment"; fi
    out=""
    if [ "${#rs_code[@]}" -gt 0 ]; then
      out="$(awk -v mode="$mode" "$rust_awk" "${rs_code[@]}")"
      rc=$?
      tool_ok awk 0 || out=""
    fi
    report
  done
fi

exit "$status"
