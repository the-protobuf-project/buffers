#!/bin/sh
# Installs cargo-deny, actionlint and shellcheck at pinned versions into
# BUFFERS_TOOLS/bin (default ~/.buffers-tools/bin), for the repository's own
# checks: cargo deny check, actionlint, shellcheck.
#
#   sh scripts/release/ci-lint-tools.sh
#
# Linux x86_64 only (the checks run on Linux in CI). The sha256 values are those
# of the release assets: cargo-deny's .sha256 file, actionlint's checksums.txt,
# and, for shellcheck, a sha256 of the asset taken when the version was chosen.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck disable=SC1091 # sourced helper; shellcheck checks it as an input of its own
. "$HERE/lib-fetch.sh"

DENY=0.22.3
ACTIONLINT=1.7.12
SHELLCHECK=0.12.0
[ "$(platform)" = linux-x86_64 ] || die "Linux x86_64 only"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT INT TERM

if [ ! -x "$BIN/cargo-deny" ]; then
  d=cargo-deny-$DENY-x86_64-unknown-linux-musl
  fetch "https://github.com/EmbarkStudios/cargo-deny/releases/download/$DENY/$d.tar.gz" \
    f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c "$tmp/deny.tgz"
  tar -xzf "$tmp/deny.tgz" -C "$tmp"
  install -m 0755 "$tmp/$d/cargo-deny" "$BIN/cargo-deny"
fi
if [ ! -x "$BIN/actionlint" ]; then
  fetch "https://github.com/rhysd/actionlint/releases/download/v$ACTIONLINT/actionlint_${ACTIONLINT}_linux_amd64.tar.gz" \
    8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8 "$tmp/al.tgz"
  tar -xzf "$tmp/al.tgz" -C "$tmp" actionlint
  install -m 0755 "$tmp/actionlint" "$BIN/actionlint"
fi
if [ ! -x "$BIN/shellcheck" ]; then
  fetch "https://github.com/koalaman/shellcheck/releases/download/v$SHELLCHECK/shellcheck-v$SHELLCHECK.linux.x86_64.tar.xz" \
    28827970d4166f58329182a0593f506ea54b40e34f18414ff43392baff9dc754 "$tmp/sc.txz"
  tar -xJf "$tmp/sc.txz" -C "$tmp"
  install -m 0755 "$tmp/shellcheck-v$SHELLCHECK/shellcheck" "$BIN/shellcheck"
fi

add_to_path
"$BIN/cargo-deny" --version
"$BIN/actionlint" -version | head -1
"$BIN/shellcheck" --version | sed -n 2p
