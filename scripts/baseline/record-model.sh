#!/bin/sh
# Records the model dump of every baseline case into OUT_DIR.
#
# Builds the dumper (testdata/_baseline/dumper, a protoc plugin) and runs
# protoc with it over each case under testdata/_baseline/cases, with
# -I proto -I inc (inc is testdata/_baseline/include). A case that protoc or
# the plugin refuses is stored as CASE.err (the error text), any other case as
# CASE.txt. The result is meant to match testdata/_baseline/model.
#
# Usage, from the repository root:  scripts/baseline/record-model.sh OUT_DIR
# OUT_DIR must not exist or must be empty. Needs go and protoc on PATH, and the tag v0.2.4.
set -eu

die() { echo "record-model: $*" >&2; exit 2; }

[ $# -eq 1 ] || die "usage: record-model.sh OUT_DIR"
out=$1
[ -d testdata/_baseline/cases ] || die "run from the repository root"
command -v protoc >/dev/null || die "protoc is not on PATH"
command -v go >/dev/null || die "go is not on PATH"
if [ -e "$out" ]; then
  [ -d "$out" ] || die "$out exists and is not a directory"
  [ -z "$(ls -A "$out")" ] || die "$out exists and is not empty"
fi

repo=$(pwd -P)
data=$repo/testdata/_baseline
mkdir -p "$out"
out=$(cd "$out" && pwd -P)

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT INT TERM

# The dumper is built on the generator it dumps, which is in git history only.
mkdir -p "$tmp/src"
git archive v0.2.4 | tar -x -C "$tmp/src" || die "cannot read the tag v0.2.4 (git fetch --tags)"
cp -R "$data/dumper" "$tmp/src/dumper"
(cd "$tmp/src" && go build -o "$tmp/bin/protoc-gen-dump" ./dumper)

for cdir in "$data"/cases/*; do
  c=$(basename "$cdir")
  w=$tmp/work/$c
  mkdir -p "$w/proto" "$w/out"
  cp -R "$data/include" "$w/inc"
  # The link file maps repository paths to paths inside the work directory.
  if [ -f "$cdir/link" ]; then
    while read -r src dst; do
      if [ -d "$repo/$src" ]; then
        mkdir -p "$w/$dst"
        cp -R "$repo/$src/." "$w/$dst/"
      else
        cp "$repo/$src" "$w/$dst"
      fi
    done <"$cdir/link"
  fi
  if [ -d "$cdir/proto" ]; then
    cp -R "$cdir/proto/." "$w/proto/"
  fi
  files=$(cd "$w/proto" && find . -name '*.proto' | sed 's|^\./||' | sort)
  set -f
  # shellcheck disable=SC2086
  set -- $files
  set +f
  # A refused case is the expected .err path; everything else must succeed.
  if (cd "$w" && protoc --plugin=protoc-gen-dump="$tmp/bin/protoc-gen-dump" \
      -I proto -I inc --dump_out=out "$@") 2>"$w/err"; then
    cp "$w/out/model.txt" "$out/$c.txt"
  else
    cp "$w/err" "$out/$c.err"
  fi
done
