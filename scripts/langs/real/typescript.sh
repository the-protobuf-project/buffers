#!/bin/sh
# Checks the TypeScript output of one target against its real npm runtime.
# Usage: sh typescript.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR
# TARGET is flatbuffers, capnp or thrift. TOOLS_DIR holds npm-typescript,
# npm-flatbuffers, npm-capnpc-ts (capnpc-ts and capnp-ts) and npm-capnp-es, each an
# npm --prefix directory; nothing is downloaded here.
# flatbuffers: tsc --strict over every file, then node runs a round trip.
# capnp: tsc --noEmit --strict over the output of capnpc-ts, and over the output of
# capnp-es compiled from the emitted .capnp files.
# Prints one line: VALUE, a tab, then the command or the reason.

target=${1:-} gen=${2:-} tools=${3:-} work=${4:-}
here=$(cd "$(dirname "$0")" && pwd)

say() { printf '%s\t%s\n' "$1" "$2"; exit 0; }
[ $# -eq 4 ] || say "not run" "usage: typescript.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR"
tools=$(cd "$tools" 2>/dev/null && pwd) || say "not run" "TOOLS_DIR does not exist"
mkdir -p "$work" || say "not run" "cannot create $work"
work=$(cd "$work" && pwd)
tsc=$tools/npm-typescript/node_modules/.bin/tsc
[ -x "$tsc" ] || say "not run" "npm-typescript is not in TOOLS_DIR"
command -v node >/dev/null 2>&1 || say "not run" "node is not on PATH"

# first_dir PATH...: the first directory that exists, or empty.
first_dir() { for d in "$@"; do [ -d "$d" ] && { printf %s "$d"; return; }; done; }

# tsc_errors LOG: the first two error lines and how many TS2307 there are.
tsc_errors() {
  n=$(grep -c 'error TS2307' "$1")
  printf '%s (%s of them TS2307)' "$(grep -m2 'error TS' "$1" | sed "s#$work/##" | cut -c1-170 | tr '\n' ' ')" "$n"
}

case $target in
  flatbuffers)
    [ -d "$tools/npm-flatbuffers/node_modules/flatbuffers" ] || say "not run" "npm-flatbuffers is not in TOOLS_DIR"
    src=$(first_dir "$gen/flatbuffers-ts" "$gen/flatbuffers-typescript" "$gen")
    [ -n "$src" ] && [ -n "$(find "$src" -name '*.ts' | head -n 1)" ] || say "not run" "no generated .ts file at $gen"
    proj=$work/ts-flatbuffers
    rm -rf "$proj"
    mkdir -p "$proj" || say "not run" "cannot create $proj"
    cp -R "$src" "$proj/gen"
    cp "$here/typescript/flatbuffers.ts.in" "$proj/roundtrip.ts"
    ln -s "$tools/npm-flatbuffers/node_modules" "$proj/node_modules"
    printf '{"type":"commonjs"}\n' >"$proj/package.json"
    log=$work/ts-flatbuffers.log
    cmd="tsc --strict --module nodenext over every .ts and roundtrip.ts, node out/roundtrip.js"
    if ! (cd "$proj" && find gen -name '*.ts' | sort | xargs "$tsc" --strict --target esnext --module nodenext --outDir out roundtrip.ts) >"$log" 2>&1; then
      say "fails" "$cmd: $(tsc_errors "$log")"
    fi
    if (cd "$proj" && node out/roundtrip.js) >"$log" 2>&1 && grep -q 'round trip ok' "$log"; then
      say "round trip" "$cmd"
    fi
    say "fails" "$cmd: $(tail -n 2 "$log" | cut -c1-160 | tr '\n' ' ')" ;;
  capnp)
    ct=$tools/npm-capnpc-ts es=$tools/npm-capnp-es
    [ -d "$ct/node_modules/capnp-ts" ] || say "not run" "npm-capnpc-ts is not in TOOLS_DIR"
    verdict=""
    # check NAME PREFIX GLOB: type-checks one generator's output against its runtime.
    check() {
      proj=$work/ts-capnp-$1
      log=$work/ts-capnp-$1.log
      (cd "$proj" && find out -name "$3" | sort | xargs "$tsc" --noEmit --strict --target esnext --module nodenext) >"$log" 2>&1
      st=$?
      if [ $st -eq 0 ]; then verdict="$verdict; $1 ok"; else verdict="$verdict; $1: $(tsc_errors "$log")"; fi
      return $st
    }
    # emit NAME PREFIX: compiles the emitted .capnp files with one generator.
    emit() {
      proj=$work/ts-capnp-$1
      rm -rf "$proj"
      mkdir -p "$proj/out" || say "not run" "cannot create $proj"
      ln -s "$2/node_modules" "$proj/node_modules"
      printf '{"type":"commonjs"}\n' >"$proj/package.json"
      files=$(cd "$schema" && find . -name '*.capnp' | sed 's#^\./##' | sort)
      # shellcheck disable=SC2086
      (cd "$schema" && capnp compile -I . -I "$capinc" -o "$2/node_modules/.bin/capnpc-ts:$proj/out" $files) >"$work/ts-capnp-$1.emit" 2>&1 \
        || say "not run" "capnp compile with $1 failed: $(head -n 1 "$work/ts-capnp-$1.emit" | cut -c1-160)"
    }
    schema=$(first_dir "$gen/capnp" "$gen")
    [ -n "$schema" ] && [ -n "$(find "$schema" -name '*.capnp' | head -n 1)" ] || say "not run" "no emitted .capnp file at $gen"
    command -v capnp >/dev/null 2>&1 || say "not run" "capnp is not on PATH"
    capinc=$(cd "$(dirname "$(command -v capnp)")/../include" 2>/dev/null && pwd) || say "not run" "the capnp include directory is not next to the capnp binary"
    cmd="capnp compile -o capnpc-ts, tsc --noEmit --strict (capnp-ts 0.9.4)"
    if [ -n "$(find "$gen/capnp-ts" -name '*.d.ts' 2>/dev/null | head -n 1)" ]; then
      # buffers ran capnpc-ts itself: check what it wrote.
      proj=$work/ts-capnp-capnpc-ts
      rm -rf "$proj"
      mkdir -p "$proj" || say "not run" "cannot create $proj"
      cp -R "$gen/capnp-ts" "$proj/out"
      ln -s "$ct/node_modules" "$proj/node_modules"
      cmd="tsc --noEmit --strict over the capnpc-ts output buffers wrote (capnp-ts 0.9.4)"
    else
      emit capnpc-ts "$ct"
    fi
    check capnpc-ts "$ct" '*.d.ts'; s1=$?
    if [ -d "$es/node_modules/capnp-es" ]; then
      # capnp-es installs a capnpc-ts binary too, and that one writes .ts files.
      emit capnp-es "$es"
      check capnp-es "$es" '*.ts'; s2=$?
      cmd="$cmd and capnp-es 0.0.17"
    else
      s2=0
    fi
    verdict=${verdict#; }
    if [ $s1 -eq 0 ] && [ $s2 -eq 0 ]; then say "type-checked" "$cmd"; fi
    say "fails" "$cmd: $verdict" ;;
  thrift)
    say "not run" "buffers writes no TypeScript for thrift: it refuses ts and js:ts" ;;
  *) say "not run" "no TypeScript check is defined for $target" ;;
esac
