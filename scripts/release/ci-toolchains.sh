#!/bin/sh
# Installs the schema compilers the toolchain tests run (BUFFERS_REQUIRE_TOOLCHAINS=1
# makes a missing one a failure): flatc, capnp, thrift, capnpc-go and capnpc-rust.
# Into BUFFERS_TOOLS/bin (default ~/.buffers-tools/bin) except capnp and thrift.
#
#   sh scripts/release/ci-toolchains.sh [compilers | plugins]
#
# compilers: flatc, capnp, thrift.   plugins: capnpc-go and capnpc-rust (need go and cargo).
# Without an argument it does both. Linux x86_64 and macOS arm64.
#
# Where each comes from:
#   flatc       the flatbuffers release asset, pinned below with its sha256. Linux
#               takes the g++-13 build; apt's flatc is too old for --go-module-name.
#   capnp       Linux: apt capnproto and libcapnp-dev (the latter holds
#               /usr/include/capnp/c++.capnp); the version is the runner image's.
#               macOS: Homebrew, which must give the recorded version or this stops.
#   thrift      Linux: apt thrift-compiler (image version). macOS: Homebrew, as capnp.
#   capnpc-go   go install of go-capnp at the tag below.
#   capnpc-rust cargo install of the capnpc crate at the version below, --locked.
# The recorded versions (capnp 1.6.1, thrift 0.25.0) are those of testdata/_baseline/PROVENANCE.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck disable=SC1091 # sourced helper; shellcheck checks it as an input of its own
. "$HERE/lib-fetch.sh"

FLATC=26.12.11
CAPNPC_GO=v3.1.0-alpha.2
CAPNPC_RUST=0.28.5
CAPNP_RECORDED=1.6.1
THRIFT_RECORDED=0.25.0
what=${1:-all}

# expect_version TOOL WANT: stops unless the output of TOOL --version holds WANT.
expect_version() {
  have=$("$1" --version 2>&1 | head -1)
  case $have in
    *"$2"*) echo "$1: $have" ;;
    *) die "$1 is '$have', the baseline was recorded with $2" ;;
  esac
}

compilers() {
  case $(platform) in
    linux-x86_64)
      asset=Linux.flatc.binary.g++-13.zip
      sha=97dc397fd2ea57241a2419030299b66dc880ba0016abe6070dce3754b6ac44f9
      sudo apt-get update
      sudo apt-get install -y capnproto libcapnp-dev thrift-compiler
      test -f /usr/include/capnp/c++.capnp ;;
    darwin-arm64)
      asset=Mac.flatc.binary.zip
      sha=ab257bb0afb60c92548e725a3a70f7005bc78aff64d3e94f6687a0b10370b61c
      brew install capnp thrift
      expect_version capnp "$CAPNP_RECORDED"
      expect_version thrift "$THRIFT_RECORDED" ;;
  esac
  if [ ! -x "$BIN/flatc" ]; then
    tmp=$(mktemp -d)
    fetch "https://github.com/google/flatbuffers/releases/download/v$FLATC/$asset" "$sha" "$tmp/flatc.zip"
    unzip -q -o "$tmp/flatc.zip" -d "$tmp"
    install -m 0755 "$tmp/flatc" "$BIN/flatc"
    rm -rf "$tmp"
  fi
  expect_version "$BIN/flatc" "$FLATC"
  capnp --version
  thrift --version
}

plugins() {
  [ -x "$BIN/capnpc-go" ] || GOBIN=$BIN go install "capnproto.org/go/capnp/v3/capnpc-go@$CAPNPC_GO"
  [ -x "$BIN/capnpc-rust" ] || cargo install capnpc --locked --version "$CAPNPC_RUST" --root "$TOOLS"
  [ -x "$BIN/capnpc-go" ] && [ -x "$BIN/capnpc-rust" ] || die "capnpc-go or capnpc-rust was not installed"
}

case $what in
  compilers) compilers ;;
  plugins) plugins ;;
  all) compilers; plugins ;;
  *) echo "usage: ci-toolchains.sh [compilers | plugins]" >&2; exit 2 ;;
esac
add_to_path
