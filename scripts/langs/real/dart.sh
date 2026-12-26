#!/bin/sh
# Checks generated Dart: dart analyze over a package that depends by path on the
# dart/ package of the flatbuffers source archive, then one round trip.
# Usage: sh dart.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR
# TOOLS_DIR holds dart-sdk/dart-sdk/bin/dart, flatbuffers-src/flatbuffers-*/dart
# and thrift-src/thrift-*/lib/dart. Prints one line: VALUE<TAB>COMMAND OR REASON.
# Downloads nothing; pub get runs --offline, so only path dependencies resolve.
here=$(cd "$(dirname "$0")" && pwd)
target=$1 gen=$2 tools=$3 work=$4
say() { printf '%s\t%s\n' "$1" "$2"; exit 0; }
[ $# -eq 4 ] || say "not run" "usage: dart.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR"
dart=$tools/dart-sdk/dart-sdk/bin/dart

# hosted DIR: the names of the dependencies of DIR/pubspec.yaml that are not path dependencies.
hosted() {
  awk '/^dependencies:/ {on=1; next} /^[^ #]/ {on=0}
       on && /^  [a-z_]+:/ {n=$1; sub(":", "", n); if ($2 != "") print n; else dep=n}
       on && /^    path:/ {dep=""}
       on && /^  [a-z_]+:$/ {print dep}' "$1/pubspec.yaml" | sort -u | tr '\n' ' '
}

case $target in
  capnp) say "not run" "capnp has no Dart generator" ;;
  thrift)
    for p in "$tools"/thrift-src/thrift-*/lib/dart; do [ -d "$p" ] && lib=$p; done
    [ -n "$lib" ] || say "not run" "the thrift source archive is not in TOOLS_DIR"
    need=$(hosted "$lib")
    [ -z "$need" ] || say "not run" "needs pub.dev (lib/dart of apache/thrift depends on: $need), not an approved source" ;;
  flatbuffers) ;;
  *) say "not run" "no Dart check for target $target" ;;
esac
[ -d "$gen" ] || say "not run" "no generated directory"
[ -x "$dart" ] || say "not run" "dart is not in TOOLS_DIR"
fbdart=""
for p in "$tools"/flatbuffers-src/flatbuffers-*/dart; do [ -d "$p" ] && fbdart=$p; done
[ -n "$fbdart" ] || say "not run" "the flatbuffers source archive is not in TOOLS_DIR"
mkdir -p "$work" || say "not run" "cannot create the work directory"
gen=$(cd "$gen" && pwd) work=$(cd "$work" && pwd) fbdart=$(cd "$fbdart" && pwd)
log=$work/dart-$target.log
pkg=$work/pkg
rm -rf "$pkg" && mkdir -p "$pkg/lib" "$pkg/bin" "$work/home" "$work/pubcache"
: >"$log"
cp -R "$gen/." "$pkg/lib/"
cp "$here/dart/main.dart" "$pkg/bin/main.dart"
printf 'name: real_runtime\npublish_to: none\nenvironment:\n  sdk: ">=3.0.0 <4.0.0"\ndependencies:\n  flat_buffers:\n    path: %s\n' \
  "$fbdart" >"$pkg/pubspec.yaml"
# Every cache and the config directory go below WORK_DIR, none to the user's home.
export HOME="$work/home" PUB_CACHE="$work/pubcache" DART_SUPPRESS_ANALYTICS=true
cd "$pkg" || say "not run" "cannot enter the work directory"
"$dart" pub get --offline >>"$log" 2>&1 || say "not run" "dart pub get --offline failed: $(grep -m1 -i 'error\|failed' "$log" | cut -c1-160)"
cmd="dart analyze (path dependency on flat_buffers); dart run bin/main.dart"
"$dart" run bin/main.dart >"$work/run.log" 2>&1
run=$?
"$dart" analyze >"$work/analyze.log" 2>&1
st=$?
cat "$work/analyze.log" "$work/run.log" >>"$log"
if [ $st -ne 0 ]; then
  first=$(grep -m1 -E '^ +error' "$work/analyze.log" | sed 's/^ *//; s#lib/##; s/\. Try .* - / - /' | cut -c1-170)
  count=$(grep -c -E '^ +error' "$work/analyze.log")
  ok="geometry round trip failed"
  [ $run -eq 0 ] && ok="geometry round trip ok"
  say "fails" "$cmd: $first ($count error(s); $ok)"
fi
[ $run -eq 0 ] || say "fails" "$cmd: round trip exit $run"
say "round trip" "$cmd"
