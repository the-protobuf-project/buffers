#!/bin/sh
# Checks crates/buffers-core/src/pb against protobuf/buffers/v1.
#
# How the Rust in src/pb is produced: it is written by hand, one file per proto
# file (schema.rs with schema_enum.rs, rpc.rs, annotations.rs), with the derive
# of prost reached through kiln_abi::prost. It is not generated: prost-build would be a build
# dependency of the crate, and the crate has none. This script is what keeps the
# hand-written types true to the protos. It asks kiln for the IR of the protos
# (kiln --emit=ir-json), lists every message field, enum value and extension
# number in the form NAME=NUMBER, lists the same from the Rust (the tag of each
# prost field, the number of each enum variant and the constants of
# annotations.rs), and fails when the two lists differ. The protos are never
# changed by it, and it writes nothing into the repository.
#
# Needs: kiln (the KILN variable, or kiln on PATH), jq, awk.
# Usage: sh scripts/check-pb.sh
set -eu

cd "$(dirname "$0")/.."
KILN="${KILN:-kiln}"
PB=crates/buffers-core/src/pb
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT INT TERM

"$KILN" --emit=ir-json="$work/ir.json" -I protobuf protobuf >/dev/null 2>&1 || {
  echo "check-pb: kiln could not compile protobuf/" >&2
  exit 1
}

# What the protos say.
jq -r '
  .files[] | select(.name | startswith("buffers/v1/"))
  | ( .messages[]? | (.name | split(".") | last) as $m
      | .fields[] | "\($m).\(.name | split(".") | last)=\(.number)" ),
    ( .enums[]? | (.name | split(".") | last) as $e
      | .values[] | "\($e).\(.name | split(".") | last)=\(.number)" ),
    ( .extensions[]? | "ext.\(.name | split(".") | last | ascii_upcase)=\(.number)" )
' "$work/ir.json" | sort > "$work/want"

# What the Rust says.
awk '
  /^pub struct / { cur = $3; kind = "m"; tag = ""; next }
  /^pub enum /   { cur = $3; kind = "e"; next }
  /^pub const /  { n = $3; sub(":", "", n); v = $6; sub(";", "", v); print "ext." n "=" v; next }
  /#\[prost\(.*tag = "[0-9]+"/ {
    match($0, /tag = "[0-9]+"/)
    tag = substr($0, RSTART + 7, RLENGTH - 8)
    next
  }
  kind == "m" && /^    pub [a-z_0-9]+:/ {
    n = $2; sub(":", "", n)
    print cur "." n "=" tag
    next
  }
  kind == "e" && /^    \/\/\/ `[A-Z0-9_]+ = [0-9]+`/ {
    doc = $2; gsub(/`/, "", doc); num = $4; gsub(/[^0-9]/, "", num); next
  }
  kind == "e" && /^    [A-Z][A-Za-z0-9]* = [0-9]+,/ {
    v = $3; sub(",", "", v)
    if (v != num) { print "mismatch " cur "." $1 ": doc says " num ", variant says " v; bad = 1 }
    print cur "." doc "=" num
  }
  END { exit bad }
' "$PB"/schema.rs "$PB"/schema_enum.rs "$PB"/rpc.rs "$PB"/annotations.rs | sort > "$work/have" || {
  cat "$work/have"
  exit 1
}

# Enum values are compared by the names that the docs of the variants give.
if diff "$work/want" "$work/have" > "$work/diff"; then
  echo "check-pb: src/pb matches protobuf/buffers/v1 ($(wc -l < "$work/want" | tr -d ' ') numbers)"
else
  echo "check-pb: src/pb differs from protobuf/buffers/v1 (< protos, > Rust):" >&2
  cat "$work/diff" >&2
  exit 1
fi
