#!/bin/sh
# Installs the two hosts the baseline and same-output comparisons run the plugin
# under, at the versions testdata/_baseline/PROVENANCE recorded with:
# protoc 37.0 and buf 1.76.0. Into BUFFERS_TOOLS/bin (default ~/.buffers-tools/bin).
#
#   sh scripts/release/ci-hosts.sh
#
# Linux x86_64 and macOS arm64 only. Each archive is checked against the sha256
# below, which was read from the release the version names.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck disable=SC1091 # sourced helper; shellcheck checks it as an input of its own
. "$HERE/lib-fetch.sh"

PROTOC=37.0
BUF=1.76.0
case $(platform) in
  linux-x86_64)
    protoc_zip=protoc-$PROTOC-linux-x86_64.zip
    protoc_sha=afa8f4004b4c8f446c03359258f6819d57bf061e6a92d5d52b42949a28c6ba88
    buf_tgz=buf-Linux-x86_64.tar.gz
    buf_sha=438d5cb18211b3109897eeb2b5665c4e34a649613cbec305f3088417a4e07f1d ;;
  darwin-arm64)
    protoc_zip=protoc-$PROTOC-osx-aarch_64.zip
    protoc_sha=72926acc267c6da43ae81b8d1ba099c700a6a453d517e44ee12980f05cd59be5
    buf_tgz=buf-Darwin-arm64.tar.gz
    buf_sha=07731b0eb0043094255d25ebc984993ad893ce7fd3f6fad6d3a30a3bab9f2c13 ;;
esac

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT INT TERM

if [ ! -x "$BIN/protoc" ]; then
  fetch "https://github.com/protocolbuffers/protobuf/releases/download/v$PROTOC/$protoc_zip" "$protoc_sha" "$tmp/protoc.zip"
  # TOOLS/bin/protoc and TOOLS/include: protoc finds google/protobuf/*.proto in ../include.
  unzip -q -o "$tmp/protoc.zip" -d "$TOOLS"
fi
if [ ! -x "$BIN/buf" ]; then
  fetch "https://github.com/bufbuild/buf/releases/download/v$BUF/$buf_tgz" "$buf_sha" "$tmp/buf.tgz"
  tar -xzf "$tmp/buf.tgz" -C "$tmp"
  install -m 0755 "$tmp/buf/bin/buf" "$BIN/buf"
fi

add_to_path
"$BIN/protoc" --version
"$BIN/buf" --version
