#!/bin/sh
# Installs the schema compilers the toolchain tests run (BUFFERS_REQUIRE_TOOLCHAINS=1
# makes a missing one a failure): flatc, flatcc, capnp, thrift, nanopb, erpcgen,
# capnpc-go and capnpc-rust.
# Into BUFFERS_TOOLS/bin (default ~/.buffers-tools/bin) except capnp and thrift.
#
#   sh scripts/release/ci-toolchains.sh [compilers | flatcc | nanopb | erpc | plugins]
#
# compilers: flatc, capnp, thrift.   flatcc: flatcc, built from source (needs cmake and make).
# plugins: capnpc-go and capnpc-rust (need go and cargo).
# nanopb: nanopb_generator and nanopb's C library (needs python3 with venv).
# erpc: erpcgen and the source tree of eRPC.
# Without an argument it does all five. Linux x86_64 and macOS arm64.
#
# Where each comes from:
#   flatc       the flatbuffers release asset, pinned below with its sha256. Linux
#               takes the g++-13 build; apt's flatc is too old for --go-module-name.
#               The C++ headers, which generated C++ needs at the same version, come from
#               the source archive of the tag (its sha256 was measured: none is published)
#               and go to BUFFERS_TOOLS/flatbuffers-include, named by FLATBUFFERS_INCLUDE.
#   flatcc      0.6.4, built from the source archive of the release tag, pinned below with
#               its sha256. The project publishes no checksum and no binary: the sha256 was
#               measured on a download of that archive, so it pins the archive, it does not
#               vouch for it. It needs cmake and make, which the runner images have. The
#               compiler goes to BUFFERS_TOOLS/bin/flatcc and its headers to
#               BUFFERS_TOOLS/include; the tests that compile the generated C headers read
#               that directory from FLATCC_INCLUDE, which this script adds to GITHUB_ENV.
#   nanopb      0.4.9.3. The generator is the wheel of PyPI, installed without looking for
#               anything else into a virtual environment, BUFFERS_TOOLS/nanopb, with the
#               one wheel it needs, protobuf; both sha256 are those PyPI publishes. The C
#               library (pb.h, pb_decode.c) is the source asset of the GitHub release, with
#               the sha256 GitHub shows; it goes to BUFFERS_TOOLS/nanopb-include, named by
#               NANOPB_INCLUDE for the test that compiles the generated C.
#   erpcgen     1.14.0, the binary of the GitHub release, with the sha256 GitHub shows. The
#               one for macOS is x86_64, so an arm64 machine needs Rosetta. The libraries
#               for C, Python and Java are the source archive of the tag (its sha256 was
#               measured: none is published); it goes to BUFFERS_TOOLS/erpc, named by
#               ERPC_HOME for the tests that call from one language to another.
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
FLATC_SRC_SHA=e08a67d118193cde575ad720f8c153984cfa2309971343cf7196612e689cb301
FLATCC=0.6.4
FLATCC_SHA=463c1cbc95777a01e103a6c961325f28e8876cb44a195b5c0f8d1117ae019580
NANOPB=0.4.9.3
NANOPB_SRC_SHA=3dcfe9e47b7ae5f5e567ca8df7a5d1c8e43996898ad20c7ef9f61c4054b2d250
NANOPB_WHL=ea/b5/6ab31589531239c3c7b5144beb571aa968189bcf87e3f592e5a2aff1f102/nanopb-0.4.9.3-py2.py3-none-any.whl
NANOPB_WHL_SHA=90f3832cf8e8861c4ce769d787a2beab935867eb333aeebb7dade1379472ffb0
PROTOBUF_WHL=f3/bc/b6e53029e29a62f5c1d0390027f4e05232454fa94a4dc888e99aaa7d78ae/protobuf-7.37.1-py3-none-any.whl
PROTOBUF_WHL_SHA=4bd055200f6efc2ce1a7bdfc73c9849092b2c12b3a3f6be4d39cc1d1c4a7331d
ERPC=1.14.0
ERPC_SRC_SHA=119db152e961f1b3bec9dae8ce719517181b7ef58f18d976649cd9e627952a21
CAPNPC_GO=v3.1.0-alpha.2
CAPNPC_RUST=0.28.5
CAPNP_RECORDED=1.6.1
THRIFT_RECORDED=0.25.0
what=${1:-all}

# expect_version TOOL WANT: stops unless the output of TOOL --version holds WANT.
expect_version() {
  # All of the output: flatcc prints its name first and the version on a later line.
  have=$("$1" --version 2>&1)
  case $have in
    *"$2"*) echo "$1: $2" ;;
    *) die "$1 is '$have', wanted $2" ;;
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
  if [ ! -d "$TOOLS/flatbuffers-include/flatbuffers" ]; then
    tmp=$(mktemp -d)
    fetch "https://github.com/google/flatbuffers/archive/refs/tags/v$FLATC.tar.gz" "$FLATC_SRC_SHA" "$tmp/src.tar.gz"
    tar -xzf "$tmp/src.tar.gz" -C "$tmp"
    mkdir -p "$TOOLS/flatbuffers-include"
    cp -R "$tmp/flatbuffers-$FLATC/include/." "$TOOLS/flatbuffers-include/"
    rm -rf "$tmp"
  fi
  capnp --version
  thrift --version
}

# flatcc: builds flatcc from its release source archive unless it is installed.
flatcc() {
  if [ ! -x "$BIN/flatcc" ] || [ ! -d "$TOOLS/include/flatcc" ]; then
    tmp=$(mktemp -d)
    fetch "https://github.com/dvidelabs/flatcc/archive/refs/tags/v$FLATCC.tar.gz" "$FLATCC_SHA" "$tmp/flatcc.tar.gz"
    tar -xzf "$tmp/flatcc.tar.gz" -C "$tmp"
    src="$tmp/flatcc-$FLATCC"
    mkdir "$tmp/build"
    (cd "$tmp/build" && cmake -DFLATCC_TEST=OFF -DFLATCC_INSTALL=OFF -DCMAKE_POLICY_VERSION_MINIMUM=3.5 "$src" && make)
    [ -x "$src/bin/flatcc" ] || die "the build of flatcc made no bin/flatcc"
    install -m 0755 "$src/bin/flatcc" "$BIN/flatcc"
    mkdir -p "$TOOLS/include"
    cp -R "$src/include/." "$TOOLS/include/"
    rm -rf "$tmp"
  fi
  expect_version "$BIN/flatcc" "$FLATCC"
}

# nanopb: the generator in a virtual environment of its own, and the C library. The
# environment belongs to one python3, so a cached one that does not run is made again.
nanopb() {
  if ! "$BIN/nanopb_generator" --version >/dev/null 2>&1; then
    tmp=$(mktemp -d)
    host=https://files.pythonhosted.org/packages
    fetch "$host/$NANOPB_WHL" "$NANOPB_WHL_SHA" "$tmp/${NANOPB_WHL##*/}"
    fetch "$host/$PROTOBUF_WHL" "$PROTOBUF_WHL_SHA" "$tmp/${PROTOBUF_WHL##*/}"
    rm -rf "$TOOLS/nanopb"
    python3 -m venv "$TOOLS/nanopb"
    "$TOOLS/nanopb/bin/pip" install --quiet --no-index --no-deps "$tmp"/*.whl
    ln -sf "$TOOLS/nanopb/bin/nanopb_generator" "$BIN/nanopb_generator"
    rm -rf "$tmp"
  fi
  if [ ! -f "$TOOLS/nanopb-include/pb.h" ]; then
    tmp=$(mktemp -d)
    fetch "https://github.com/nanopb/nanopb/releases/download/nanopb-$NANOPB/nanopb-$NANOPB.tar.gz" "$NANOPB_SRC_SHA" "$tmp/src.tar.gz"
    tar -xzf "$tmp/src.tar.gz" -C "$tmp"
    mkdir -p "$TOOLS/nanopb-include"
    cp "$tmp"/nanopb/pb*.[ch] "$TOOLS/nanopb-include/"
    rm -rf "$tmp"
  fi
  expect_version "$BIN/nanopb_generator" "$NANOPB"
}

erpc() {
  case $(platform) in
    linux-x86_64) asset=Linux_x64.zip sha=9b4e12a5a204c5e19122a09f66dc36cc714a8048386bd0fdae7b147a7d4f4495 ;;
    *) asset=Mac.zip sha=99f93ea651fbceffa915579e78a7e7d57972d1080ac4830119889e808f48bb11 ;;
  esac
  if [ ! -x "$BIN/erpcgen" ] || [ ! -d "$TOOLS/erpc/erpc_c" ]; then
    tmp=$(mktemp -d)
    fetch "https://github.com/EmbeddedRPC/erpc/releases/download/$ERPC/$asset" "$sha" "$tmp/erpcgen.zip"
    unzip -q "$tmp/erpcgen.zip" -d "$tmp/bin"
    found=$(find "$tmp/bin" -type f -name erpcgen)
    [ -n "$found" ] || die "$asset has no erpcgen"
    install -m 0755 "$found" "$BIN/erpcgen"
    fetch "https://github.com/EmbeddedRPC/erpc/archive/refs/tags/$ERPC.tar.gz" "$ERPC_SRC_SHA" "$tmp/src.tar.gz"
    tar -xzf "$tmp/src.tar.gz" -C "$tmp"
    rm -rf "$TOOLS/erpc"
    mv "$tmp/erpc-$ERPC" "$TOOLS/erpc"
    rm -rf "$tmp"
  fi
  expect_version "$BIN/erpcgen" "$ERPC"
}

plugins() {
  [ -x "$BIN/capnpc-go" ] || GOBIN=$BIN go install "capnproto.org/go/capnp/v3/capnpc-go@$CAPNPC_GO"
  [ -x "$BIN/capnpc-rust" ] || cargo install capnpc --locked --version "$CAPNPC_RUST" --root "$TOOLS"
  [ -x "$BIN/capnpc-go" ] && [ -x "$BIN/capnpc-rust" ] || die "capnpc-go or capnpc-rust was not installed"
}

case $what in
  compilers) compilers ;;
  flatcc) flatcc ;;
  nanopb) nanopb ;;
  erpc) erpc ;;
  plugins) plugins ;;
  all) compilers; flatcc; nanopb; erpc; plugins ;;
  *) echo "usage: ci-toolchains.sh [compilers | flatcc | nanopb | erpc | plugins]" >&2; exit 2 ;;
esac
add_to_path
# The include directories, for the later steps of a GitHub job.
if [ -n "${GITHUB_ENV:-}" ] && [ -d "$TOOLS/flatbuffers-include" ]; then echo "FLATBUFFERS_INCLUDE=$TOOLS/flatbuffers-include" >> "$GITHUB_ENV"; fi
if [ -n "${GITHUB_ENV:-}" ] && [ -d "$TOOLS/include/flatcc" ]; then echo "FLATCC_INCLUDE=$TOOLS/include" >> "$GITHUB_ENV"; fi
if [ -n "${GITHUB_ENV:-}" ] && [ -d "$TOOLS/nanopb-include" ]; then echo "NANOPB_INCLUDE=$TOOLS/nanopb-include" >> "$GITHUB_ENV"; fi
if [ -n "${GITHUB_ENV:-}" ] && [ -d "$TOOLS/erpc" ]; then echo "ERPC_HOME=$TOOLS/erpc" >> "$GITHUB_ENV"; fi
