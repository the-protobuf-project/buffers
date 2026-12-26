#!/usr/bin/env bash
# The cells of the language table: "TARGET LANGUAGE GROUP" per line.
# The main cells are the lists that "buffers targets" prints (flatbuffers 16, with
# c, which flatcc compiles, capnp 9, thrift 30, ros 3, wire 3). The extra cells are spellings the README
# table names that are not in those lists.

cell_list() {
  local l
  for l in c cpp csharp dart go java kotlin kotlin-kmp lobster lua nim php python rust swift ts; do
    echo "flatbuffers $l main"
  done
  for l in 'c++' cpp go rust java kotlin python ts csharp; do echo "capnp $l main"; done
  for l in c_glib cl cpp d dart delphi erl go gv haxe html java javame js json kotlin lua \
    markdown mmd netstd ocaml perl php py rb rs st swift xml xsd; do
    echo "thrift $l main"
  done
  for l in c cpp python; do echo "ros $l main"; done
  for l in kotlin java swift; do echo "wire $l main"; done
  echo "flatbuffers typescript extra"
  echo "capnp dart extra"
  echo "capnp swift extra"
  echo "thrift ts extra"
  echo "thrift js:ts extra"
}

# Prints the directory name of a cell: letters, digits, dash and underscore.
cell_dir_name() { printf '%s' "$1" | tr -c 'A-Za-z0-9_\n-' '_'; }
