#!/bin/sh
# Checks the Rust output of one target against its real runtime crate.
# Usage: sh rust.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR
# TARGET is flatbuffers, capnp or thrift. GENERATED_DIR is the generated/ directory
# of a cell, or the language directory inside it. TOOLS_DIR/cargo-home must hold
# the crates (flatbuffers, capnp, thrift); nothing is downloaded here.
# Prints one line: VALUE, a tab, then the command or the reason.

target=${1:-} gen=${2:-} tools=${3:-} work=${4:-}
here=$(cd "$(dirname "$0")" && pwd)

say() { printf '%s\t%s\n' "$1" "$2"; exit 0; }
[ $# -eq 4 ] || say "not run" "usage: rust.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR"
command -v cargo >/dev/null 2>&1 || say "not run" "cargo is not on PATH"
tools=$(cd "$tools" 2>/dev/null && pwd) || say "not run" "TOOLS_DIR does not exist"
[ -d "$tools/cargo-home" ] || say "not run" "cargo-home is not in TOOLS_DIR"
[ -d "$here/rust/$target" ] || say "not run" "no Rust check is defined for $target"

# The language directory: gen/TARGET-* when it exists, else gen itself.
src=$gen
for d in "$gen/$target"-*; do [ -d "$d" ] && src=$d && break; done
[ -d "$src" ] || say "not run" "no generated directory at $gen"

proj=$work/rust-$target
rm -rf "$proj"
mkdir -p "$proj/src" || say "not run" "cannot create $proj"
cp "$here/rust/$target/Cargo.toml" "$proj/Cargo.toml"

# Writes mod.rs in DIR and below: one pub mod line per .rs file and per directory.
mods() {
  : >"$1/mod.rs"
  for e in "$1"/*; do
    n=$(basename "$e")
    if [ -d "$e" ]; then
      printf 'pub mod %s;\n' "$n" >>"$1/mod.rs"
      mods "$e"
    elif [ "${n%.rs}" != "$n" ] && [ "$n" != mod.rs ]; then
      printf 'pub mod %s;\n' "${n%.rs}" >>"$1/mod.rs"
    fi
  done
}

case $target in
  flatbuffers)
    # One module tree, declared by the mod.rs that flatc writes at its root.
    [ -f "$src/mod.rs" ] || say "not run" "no mod.rs in $src"
    cp -R "$src" "$proj/src/schema"
    printf 'pub mod schema;\n' >"$proj/src/lib.rs"
    ;;
  capnp)
    # These files name each other as crate::NAME_capnp, so every file becomes a
    # top-level module, by its base name.
    pat='*_capnp.rs'
    : >"$proj/src/lib.rs"
    find "$src" -name "$pat" | sort >"$work/rust-$target.list"
    [ -s "$work/rust-$target.list" ] || say "not run" "no $pat file in $src"
    while IFS= read -r f; do
      n=$(basename "$f")
      cp "$f" "$proj/src/$n"
      printf 'pub mod %s;\n' "${n%.rs}" >>"$proj/src/lib.rs"
    done <"$work/rust-$target.list"
    ;;
  thrift)
    # thrift names a module after the namespace plus the file (use crate::a::b::file),
    # so each file goes under its namespace directory, read from its .thrift source.
    base=$(dirname "$src")
    find "$src" -name '*.rs' | sort >"$work/rust-$target.list"
    while IFS= read -r f; do
      rel=${f#"$src"/}
      th=$base/thrift/${rel%.rs}.thrift
      ns=""
      [ -f "$th" ] && ns=$(sed -n 's/^namespace \* *\([A-Za-z0-9_.]*\).*/\1/p' "$th" | head -n 1)
      dest=$proj/src/$(printf '%s' "$ns" | tr . /)
      mkdir -p "$dest"
      cp "$f" "$dest/"
    done <"$work/rust-$target.list"
    mods "$proj/src"
    mv "$proj/src/mod.rs" "$proj/src/lib.rs"
    ;;
  *) say "not run" "no Rust check is defined for $target" ;;
esac
[ -f "$here/rust/$target/main.rs" ] && cp "$here/rust/$target/main.rs" "$proj/src/main.rs"

export CARGO_HOME="$tools/cargo-home"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$work/cargo-target}"
log=$work/rust-$target.log
cmd="cargo check --offline"
if ! (cd "$proj" && cargo check --offline --message-format short) >"$log" 2>&1; then
  if grep -q 'no matching package\|failed to download\|offline' "$log" && ! grep -q 'error\[E' "$log"; then
    say "not run" "the crate is not in TOOLS_DIR/cargo-home: $(grep -m1 -e 'error' "$log" | cut -c1-200)"
  fi
  say "fails" "$cmd: $(grep -m3 -e 'error' "$log" | cut -c1-160 | tr '\n' ' ')"
fi
[ -f "$proj/src/main.rs" ] || say "compiled" "$cmd"

cmd="$cmd, cargo run --offline --bin roundtrip"
if (cd "$proj" && cargo run --offline --quiet --bin roundtrip) >"$log" 2>&1 && grep -q 'round trip ok' "$log"; then
  say "round trip" "$cmd"
fi
say "fails" "$cmd: $(tail -n 3 "$log" | cut -c1-160 | tr '\n' ' ')"
