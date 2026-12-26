#!/bin/sh
# Helpers for the CI install scripts (ci-hosts.sh, ci-toolchains.sh, ci-lint-tools.sh).
# Sourced, never run. Every download is checked against a sha256 written in the
# script that asks for it, so a changed or swapped release asset fails the job.

# Where the tools go: TOOLS/bin. CI caches TOOLS and adds TOOLS/bin to PATH.
TOOLS=${BUFFERS_TOOLS:-$HOME/.buffers-tools}
BIN=$TOOLS/bin
mkdir -p "$BIN"

die() { echo "$0: $*" >&2; exit 1; }

# platform: prints linux-x86_64 or darwin-arm64; any other machine is refused.
platform() {
  case "$(uname -s)/$(uname -m)" in
    Linux/x86_64) echo linux-x86_64 ;;
    Darwin/arm64) echo darwin-arm64 ;;
    *) die "no pinned download for $(uname -s)/$(uname -m) (Linux x86_64 and macOS arm64 only)" ;;
  esac
}

# sha256_of FILE: the sha256 of FILE as 64 hex digits.
sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

# fetch URL SHA256 FILE: downloads URL to FILE and stops unless it has that sha256.
fetch() {
  curl -fsSL --retry 3 -o "$3" "$1" || die "download failed: $1"
  got=$(sha256_of "$3")
  [ "$got" = "$2" ] || die "sha256 mismatch for $1: expected $2, got $got"
}

# add_to_path: puts BIN on the PATH of the later steps of a GitHub job.
add_to_path() {
  if [ -n "${GITHUB_PATH:-}" ]; then echo "$BIN" >> "$GITHUB_PATH"; fi
}
