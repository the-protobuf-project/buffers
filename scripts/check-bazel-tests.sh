#!/bin/sh
# Fails when the test files of a crate and the test targets of its BUILD.bazel disagree.
#
#   sh scripts/check-bazel-tests.sh [ROOT]     ROOT is the repository (default: this one)
#
# Every crates/*/tests/*.rs must be named in crates/*/BUILD.bazel, either in a
# names = [...] list of integration_tests or kiln_integration_tests (as "NAME") or as a
# source (as "tests/NAME.rs", for the helpers that tests include with #[path]). And every
# name and every "tests/NAME.rs" in a BUILD.bazel must be a file. Files in subdirectories
# of tests/ are reached by a glob and are not looked at. Reads only; no Bazel needed.
set -eu
root=${1:-$(cd "$(dirname "$0")/.." && pwd -P)}
status=0
tmp=$(mktemp -d "${TMPDIR:-/tmp}/check-bazel-tests.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

fail() { echo "$1"; status=1; }

# names_of BUILD: the quoted strings inside every names = [...] list, one per line.
names_of() {
  awk '
    /names = \[/ { inlist = 1 }
    inlist {
      line = $0
      while (match(line, /"[^"]*"/)) {
        print substr(line, RSTART + 1, RLENGTH - 2)
        line = substr(line, RSTART + RLENGTH)
      }
      if ($0 ~ /\]/) inlist = 0
    }
  ' "$1"
}

# sources_of BUILD: NAME of every "tests/NAME.rs" string, one per line.
sources_of() {
  grep -o '"tests/[A-Za-z0-9_]*\.rs"' "$1" | sed 's|"tests/||; s|\.rs"||' || true
}

found=0
for build in "$root"/crates/*/BUILD.bazel; do
  [ -f "$build" ] || continue
  crate=$(dirname "$build")
  rel=${crate#"$root"/}
  names_of "$build" | sort -u > "$tmp/names"
  sources_of "$build" | sort -u > "$tmp/sources"
  sort -u "$tmp/names" "$tmp/sources" > "$tmp/named"
  : > "$tmp/files"
  for f in "$crate"/tests/*.rs; do
    [ -f "$f" ] && basename "$f" .rs >> "$tmp/files"
  done
  sort -u "$tmp/files" -o "$tmp/files"
  found=$((found + $(wc -l < "$tmp/files")))

  # A file that no name or source mentions.
  for n in $(comm -23 "$tmp/files" "$tmp/named"); do
    fail "$rel/BUILD.bazel: $rel/tests/$n.rs is not a test target; add \"$n\" to a names list"
  done
  # A name or source that has no file.
  for n in $(comm -13 "$tmp/files" "$tmp/named"); do
    fail "$rel/BUILD.bazel: \"$n\" has no file $rel/tests/$n.rs"
  done
done

if [ "$status" -eq 0 ]; then
  echo "check-bazel-tests: $found test files, all named in their BUILD.bazel, every name has a file"
fi
exit "$status"
