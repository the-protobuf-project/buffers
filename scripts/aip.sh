#!/usr/bin/env bash
# Lint the protos this repository owns with kiln, as AIP lint, and fail on any
# warning.
#
# There is no configuration file and no disabled rule: kiln runs with its
# defaults, and -D warnings turns every warning into an error. buffers generates
# serialization schemas *from* AIP-shaped protos, and a vocabulary that does not
# itself pass the linter would be telling its users to meet a bar it ducks.
#
# Three modules are linted: protobuf/, the vocabulary users import, and
# examples/proto and examples/erpc/proto, which readers copy and so are held to the
# same bar. Every run happens even if one fails, so one pass reports every finding.
#
# kiln resolves imports itself, so unlike api-linter it needs no descriptor
# set built first; each module is the file set, and protobuf/ is also an
# include root for examples/proto.
#
# kiln is found through the KILN variable, else on PATH. Flags changed between
# kiln releases, so a kiln older than the version below is refused rather than
# run with flags it may read differently.
set -euo pipefail

min_version="0.4.4"

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

kiln="${KILN:-}"
if [ -z "$kiln" ]; then
  kiln="$(command -v kiln || true)"
fi
if [ -z "$kiln" ] || [ ! -x "$kiln" ]; then
  echo "aip.sh: kiln not found: set KILN to the kiln binary or put kiln on PATH" >&2
  echo "aip.sh: kiln $min_version or newer is required" >&2
  exit 127
fi

# `kiln --version` prints "kiln 0.4.4". Take the last word, and keep only
# the numeric part so a suffix such as "-rc1" does not break the comparison.
found="$("$kiln" --version 2>/dev/null | awk 'NR == 1 { print $NF }')"
found="${found%%-*}"
found="${found%%+*}"

# True when version $1 is at least version $2, compared field by field as
# numbers; a missing field counts as 0.
version_at_least() {
  local IFS=.
  local -a have want
  read -r -a have <<<"$1"
  read -r -a want <<<"$2"
  local i h w
  for i in 0 1 2; do
    h="${have[$i]:-0}"
    w="${want[$i]:-0}"
    case "$h$w" in
      *[!0-9]*) return 1 ;;
    esac
    if [ "$h" -gt "$w" ]; then return 0; fi
    if [ "$h" -lt "$w" ]; then return 1; fi
  done
  return 0
}

if ! version_at_least "$found" "$min_version"; then
  echo "aip.sh: $kiln is kiln ${found:-of unknown version}; kiln $min_version or newer is required" >&2
  echo "aip.sh: set KILN to a newer kiln binary, or upgrade the one on PATH" >&2
  exit 1
fi

# Run from the repository root so a stray kiln.yaml in the caller's directory
# cannot change the result, and capture the exit code instead of letting
# `set -e` end the script before the closing line prints.
cd "$root"
echo "==> protobuf (kiln $found)"
status=0
"$kiln" -D warnings -I protobuf protobuf || status=$?

echo "==> examples/proto"
"$kiln" -D warnings -I examples/proto -I protobuf examples/proto || status=$?

echo "==> examples/erpc/proto"
"$kiln" -D warnings -I examples/erpc/proto -I protobuf examples/erpc/proto || status=$?

if [ "$status" -eq 0 ]; then
  echo "==> clean: no AIP findings"
fi
exit "$status"
