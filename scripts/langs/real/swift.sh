#!/bin/sh
# Builds generated Swift with swift build, against the Swift sources of the
# flatbuffers release (TOOLS_DIR/flatbuffers-src/flatbuffers-*/swift/Sources),
# then runs one round trip. Usage: sh swift.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR
# Prints one line: VALUE<TAB>COMMAND OR REASON. Downloads nothing.
here=$(cd "$(dirname "$0")" && pwd)
target=$1 gen=$2 tools=$3 work=$4
say() { printf '%s\t%s\n' "$1" "$2"; exit 0; }
[ $# -eq 4 ] || say "not run" "usage: swift.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR"
case $target in
  flatbuffers) ;;
  capnp) say "not run" "capnp has no Swift generator" ;;
  thrift) [ -d "$gen" ] && [ -n "$(find "$gen" -name '*.swift' 2>/dev/null | head -n1)" ] \
    || say "not run" "this thrift has no swift generator, so no Swift was written" ;;
  ros | wire) say "not run" "schema only: the consuming build runs the code generator" ;;
  *) say "not run" "no Swift check for target $target" ;;
esac
[ -d "$gen" ] || say "not run" "no generated directory"
command -v swift >/dev/null 2>&1 || say "not run" "swift is not installed"
src=""
for p in "$tools"/flatbuffers-src/flatbuffers-*/swift/Sources; do [ -d "$p" ] && src=$p; done
[ -n "$src" ] || say "not run" "the flatbuffers source archive is not in TOOLS_DIR"
mkdir -p "$work" || say "not run" "cannot create the work directory"
gen=$(cd "$gen" && pwd) work=$(cd "$work" && pwd) src=$(cd "$src" && pwd)
log=$work/swift-$target.log
pkg=$work/pkg
rm -rf "$pkg" && mkdir -p "$pkg/Sources/Generated" "$pkg/Sources/Roundtrip"
: >"$log"
cp "$here/swift/Package.swift" "$pkg/Package.swift"
cp "$here/swift/main.swift" "$pkg/Sources/Roundtrip/main.swift"
ln -s "$src/Common" "$pkg/Sources/Common"
ln -s "$src/FlatBuffers" "$pkg/Sources/FlatBuffers"
n=0
for f in $(find "$gen" -type f -name '*.swift' | sort); do
  n=$((n + 1))
  cp "$f" "$pkg/Sources/Generated/$(printf %s "$f" | cksum | cut -d' ' -f1)_$(basename "$f")"
done
[ "$n" -gt 0 ] || say "not run" "no Swift file in GENERATED_DIR"
# Every cache goes below WORK_DIR, none to the user's home.
mkdir -p "$work/home" "$work/cache" "$work/clang"
cmd="swift build (package over flatbuffers swift/Sources and the generated files); run Roundtrip"
export HOME="$work/home" CLANG_MODULE_CACHE_PATH="$work/clang"
(cd "$pkg" && swift build --disable-sandbox --cache-path "$work/cache" --scratch-path "$work/scratch" \
  --manifest-cache none) >>"$log" 2>&1 \
  || say "fails" "$cmd: $(sed "s/$(printf '\033')\[[0-9;]*m//g" "$log" | grep -m1 -E '\.swift:[0-9]+:[0-9]+: error' | sed "s#$pkg/Sources/Generated/[0-9]*_##" | cut -c1-200)"
"$work/scratch/debug/Roundtrip" >>"$log" 2>&1 || say "fails" "$cmd: round trip exit $?"
say "round trip" "$cmd"
