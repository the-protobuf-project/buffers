#!/usr/bin/env bash
export VALUE
# check_cell TARGET LANG OUTDIR: sets VALUE for one cell that generated.
# OUTDIR is the directory of the language output, below the cell's generated/.

check_cell() {
  local t=$1 l=$2 d=$3
  VALUE=""
  case "$t/$l" in
    ros/* | wire/*)
      VALUE="generated only (schema only: the consuming build runs the code generator)"
      return ;;
    capnp/python)
      VALUE="generated only (runtime-loaded: python compiles nothing, pycapnp is not installed)"
      return ;;
  esac
  if [ -z "$d" ] || [ -z "$(find "$d" -type f | head -n1)" ]; then
    VALUE="generated only (the generator exited 0 and wrote no file)"
    return
  fi
  case "$t/$l" in
    flatbuffers/cpp) cxx "$d" '*_generated.h' flatbuffers hdr ;;
    flatbuffers/go)
      gobuild example.com/m/flatbuffers "github.com/google/flatbuffers v$FLATC_VERSION+incompatible" "$d" ;;
    flatbuffers/rust) syntax syntax-checked "rustfmt --emit stdout" "$d" '*.rs' rf ;;
    flatbuffers/python) syntax syntax-checked "python3 -m py_compile" "$d" '*.py' pyc ;;
    flatbuffers/swift) syntax syntax-checked "swiftc -parse" "$d" '*.swift' swiftc -parse ;;
    flatbuffers/lua) syntax syntax-checked "luajit -bl" "$d" '*.lua' lj ;;
    flatbuffers/ts | flatbuffers/typescript) check_ts "$d" ;;
    flatbuffers/java) VALUE="generated only (javac needs the flatbuffers jar, not on this machine)" ;;
    flatbuffers/csharp) gen_only dotnet "dotnet is not installed" ;;
    flatbuffers/dart) gen_only dart "dart is not installed" ;;
    flatbuffers/kotlin | flatbuffers/kotlin-kmp) gen_only kotlinc "kotlinc is not installed" ;;
    flatbuffers/lobster) gen_only lobster "lobster is not installed" ;;
    flatbuffers/nim) gen_only nim "nim is not installed" ;;
    flatbuffers/php) gen_only php "php is not installed" ;;
    capnp/c++ | capnp/cpp) cxx "$d" '*.capnp.c++' capnp src ;;
    capnp/go)
      gobuild example.com/m/capnp "capnproto.org/go/capnp/v3 v3.0.0" "$d" ;;
    capnp/rust) syntax syntax-checked "rustfmt --emit stdout" "$d" '*.rs' rf ;;
    thrift/cpp) cxx "$d" '*.cpp' thrift src ;;
    thrift/go)
      gobuild example.com/m/thrift "github.com/apache/thrift v$THRIFT_VERSION" "$d" ;;
    thrift/py) syntax syntax-checked "python3 -m py_compile" "$d" '*.py' pyc ;;
    thrift/rb) syntax syntax-checked "ruby -c" "$d" '*.rb' ruby -c ;;
    thrift/js) syntax syntax-checked "node --check" "$d" '*.js' node --check ;;
    thrift/lua) syntax syntax-checked "luajit -bl" "$d" '*.lua' lj ;;
    thrift/rs) syntax syntax-checked "rustfmt --emit stdout" "$d" '*.rs' rf ;;
    thrift/json) syntax syntax-checked "python3 -m json.tool" "$d" '*.json' python3 -I -m json.tool ;;
    thrift/xml | thrift/xsd)
      syntax syntax-checked "python3 xml.etree.ElementTree.parse" "$d" "*.$l" xmlok ;;
    thrift/java | thrift/javame) VALUE="generated only (javac needs the libthrift jar, not on this machine)" ;;
    thrift/kotlin) gen_only kotlinc "kotlinc is not installed" ;;
    thrift/dart) gen_only dart "dart is not installed" ;;
    thrift/php) gen_only php "php is not installed" ;;
    thrift/erl) gen_only erlc "erlc is not installed" ;;
    thrift/ocaml) gen_only ocamlfind "ocaml is not installed" ;;
    thrift/netstd) gen_only dotnet "dotnet is not installed" ;;
    thrift/d) gen_only dmd "dmd is not installed" ;;
    thrift/delphi) gen_only dcc64 "no Delphi compiler is installed" ;;
    thrift/cl) gen_only sbcl "sbcl is not installed" ;;
    thrift/haxe) gen_only haxe "haxe is not installed" ;;
    thrift/st) gen_only gst "no Smalltalk is installed" ;;
    thrift/perl) VALUE="generated only (the Thrift perl runtime is not on this machine)" ;;
    thrift/c_glib) VALUE="generated only (no check defined: the Thrift GLib runtime is not on this machine)" ;;
    thrift/gv) gen_only dot "graphviz is not installed" ;;
    thrift/html | thrift/markdown | thrift/mmd)
      VALUE="generated only (documentation output, nothing to compile)" ;;
    *) VALUE="generated only (no check is defined for this cell)" ;;
  esac
}

# check_ts DIR: tsc over every generated .ts file, offline; the flatbuffers
# runtime is stubbed because it is not on this machine.
check_ts() {
  local d=$1 st
  if [ ! -x "$WORK/node_modules/.bin/tsc" ]; then
    VALUE="not run (typescript is not installed in the work directory)"
    return
  fi
  cp "$HERE/langs/flatbuffers.d.ts" "$d/flatbuffers-stub.d.ts"
  (cd "$d" && find . -name '*.ts' | sort | xargs "$WORK/node_modules/.bin/tsc" --noEmit --strict \
    --target es2020 --module esnext --moduleResolution bundler --skipLibCheck) >"$LOG" 2>&1
  st=$?
  verdict syntax-checked "tsc --noEmit --strict, flatbuffers runtime stubbed" "$st"
}
