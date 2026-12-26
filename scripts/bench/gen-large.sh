#!/bin/sh
# gen-large.sh: writes a synthetic proto tree for timing the buffers plugin.
#
#   gen-large.sh OUT_DIR [FILES] [MESSAGES_PER_FILE]
#
# OUT_DIR must not exist. It gets the layout that time.sh reads:
#   proto/   the inputs (bench/pN/v1/fI.proto)
#   inc/     buffers/v1 options, copied from this repository
# The tree is the same on every call: names and numbers come from the loop
# counters, nothing from random numbers or the date.
#
# Names: a message is M<file>x<n> and a method is Get<file>, Update<file> and so
# on, so that no two methods of a package share a name, and no two messages of a
# package share a name after the ROS target removes underscores and joins the
# words (M1_12 and M11_2 would both become M112; M1x12 and M11x2 stay apart).
#
# Layout: FILES files (default 24) spread over 4 packages that import each other
# (file I imports file I-1 and file I-4), each with MESSAGES_PER_FILE messages
# (default 40). A message has scalar, repeated, map, oneof, nested message,
# nested enum and cross-file fields. Every second file has a service with
# unary, server-streaming, client-streaming and bidirectional methods. Some
# messages and fields carry buffers.v1 options, as in examples/proto.
# Needs awk. Exit 2 on a wrong call.
set -eu
die() { echo "gen-large: $*" >&2; exit 2; }

[ $# -ge 1 ] && [ $# -le 3 ] || die "usage: gen-large.sh OUT_DIR [FILES] [MESSAGES_PER_FILE]"
out=$1
files=${2:-24}
msgs=${3:-40}
case $files in ''|*[!0-9]*) die "FILES must be a number" ;; esac
case $msgs in ''|*[!0-9]*) die "MESSAGES_PER_FILE must be a number" ;; esac
[ "$files" -ge 1 ] && [ "$msgs" -ge 6 ] || die "need FILES >= 1 and MESSAGES_PER_FILE >= 6"
[ ! -e "$out" ] || die "refusing to overwrite $out"
here=$(cd "$(dirname "$0")" && pwd -P)
src=$here/../../protobuf/buffers/v1
[ -f "$src/annotations.proto" ] || die "no buffers/v1 protos at $src"
mkdir -p "$out/proto" "$out/inc/buffers/v1" || die "cannot make $out"
cp "$src/annotations.proto" "$src/rpc.proto" "$src/schema.proto" "$out/inc/buffers/v1/" || die "copy buffers/v1"

awk -v files="$files" -v msgs="$msgs" -v out="$out/proto" -v pkgs=4 '
function dir(i) { return "bench/p" (i % pkgs) "/v1" }
function path(i) { return dir(i) "/f" i ".proto" }
function w(s) { print s > f }
function body(i, j,    kind, k, prev) {
  kind = j % 5
  w("// M" i "x" j " is message " j " of file " i ".")
  w("message M" i "x" j " {")
  if (kind == 0) {
    # A fixed-size struct: scalars only, as the sensors example does.
    w("  option (buffers.v1.message) = {layout: LAYOUT_STRUCT};")
    w("  float x = 1;")
    w("  float y = 2;")
    w("  float z = 3;")
    w("  int32 id = 4;")
    w("}")
    w("")
    return
  }
  if (kind == 1) w("  option (buffers.v1.message) = {fbs_original_order: true};")
  w("  enum Level {")
  w("    LEVEL_UNSPECIFIED = 0;")
  w("    LEVEL_LOW = 1;")
  w("    LEVEL_HIGH = 2;")
  w("  }")
  w("  message Part {")
  w("    string label = 1;")
  w("    int32 weight = 2;")
  w("    repeated double samples = 3;")
  w("  }")
  if (j % 3 == 0) w("  string name = 1 [(buffers.v1.field) = {max_len: 32}];")
  else w("  string name = 1;")
  w("  int32 id = 2;")
  w("  int64 count = 3;")
  w("  uint32 flags = 4;")
  w("  double score = 5;")
  w("  bool active = 6;")
  w("  bytes payload = 7;")
  w("  repeated string tags = 8;")
  w("  repeated int32 values = 9;")
  w("  map<string, int32> counters = 10;")
  w("  map<int32, Part> parts = 11;")
  w("  oneof choice {")
  w("    string text = 12;")
  w("    int64 number = 13;")
  w("    Part part = 14;")
  w("  }")
  w("  Part main = 15;")
  w("  repeated Part extra = 16;")
  w("  Level level = 17;")
  w("  F" i "Color color = 18;")
  if (i > 0) {
    k = (j * 7 + i) % msgs
    if (k % 5 == 0) k = k + 1
    if (k >= msgs) k = k - 2
    w("  bench.p" ((i - 1) % pkgs) ".v1.M" (i - 1) "x" k " link = 19;")
  }
  if (i >= pkgs) {
    k = (j * 3 + i) % msgs
    if (k % 5 == 0) k = k + 1
    if (k >= msgs) k = k - 2
    w("  M" (i - pkgs) "x" k " peer = 21;")
  }
  if (j > 1 && (j - 1) % 5 != 0) w("  M" i "x" (j - 1) " prev = 20;")
  w("}")
  w("")
}
BEGIN {
  for (i = 0; i < files; i++) {
    f = out "/" path(i)
    system("mkdir -p \"" out "/" dir(i) "\"")
    w("syntax = \"proto3\";")
    w("")
    w("package bench.p" (i % pkgs) ".v1;")
    w("")
    w("import \"buffers/v1/annotations.proto\";")
    if (i >= 1) w("import \"" path(i - 1) "\";")
    if (i >= pkgs) w("import \"" path(i - pkgs) "\";")
    w("")
    w("option go_package = \"example.com/bench/p" (i % pkgs) "v1;p" (i % pkgs) "v1\";")
    w("option (buffers.v1.file) = {")
    w("  namespace: \"bench.p" (i % pkgs) ".v1\"")
    w("  ros_package: \"bench_p" (i % pkgs) "_msgs\"")
    w("};")
    w("")
    w("// F" i "Color is the enum of file " i ".")
    w("enum F" i "Color {")
    if (i % 2 == 0) w("  option (buffers.v1.enumeration) = {underlying: INT_WIDTH_UINT8};")
    w("  F" i "_COLOR_UNSPECIFIED = 0;")
    w("  F" i "_COLOR_RED = 1;")
    w("  F" i "_COLOR_GREEN = 2;")
    w("  F" i "_COLOR_BLUE = 3;")
    w("}")
    w("")
    for (j = 0; j < msgs; j++) body(i, j)
    if (i % 2 == 0) {
      w("// S" i " is the service of file " i ".")
      w("service S" i " {")
      w("  rpc Get" i "(M" i "x1) returns (M" i "x2);")
      w("  rpc Update" i "(M" i "x2) returns (M" i "x1);")
      w("  rpc Watch" i "(M" i "x1) returns (stream M" i "x2);")
      w("  rpc Upload" i "(stream M" i "x2) returns (M" i "x1);")
      w("  rpc Chat" i "(stream M" i "x1) returns (stream M" i "x2) {")
      w("    option (buffers.v1.method) = {transport: TRANSPORT_TOPIC, topic: \"chat" i "\"};")
      w("  }")
      w("}")
    }
    close(f)
  }
}' </dev/null || die "awk failed"
n=$(find "$out/proto" -name '*.proto' | wc -l | tr -d ' ')
echo "gen-large: $n files, $files x $msgs messages, in $out"
