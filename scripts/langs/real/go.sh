#!/bin/sh
# Checks the Go output of one target against its real runtime module.
# Usage: sh go.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR
# TARGET is flatbuffers, capnp or thrift. GENERATED_DIR is the generated/ directory
# of a cell, or the language directory inside it. TOOLS_DIR/gomod must be a module
# cache that holds the runtime (flatbuffers, capnp, thrift); nothing is downloaded
# here: go runs with GOPROXY=off against the go.sum kept in real/go/TARGET.
# Prints one line: VALUE, a tab, then the command or the reason.

target=${1:-} gen=${2:-} tools=${3:-} work=${4:-}
here=$(cd "$(dirname "$0")" && pwd)

say() { printf '%s\t%s\n' "$1" "$2"; exit 0; }
[ $# -eq 4 ] || say "not run" "usage: go.sh TARGET GENERATED_DIR TOOLS_DIR WORK_DIR"
command -v go >/dev/null 2>&1 || say "not run" "go is not on PATH"
tools=$(cd "$tools" 2>/dev/null && pwd) || say "not run" "TOOLS_DIR does not exist"
[ -d "$tools/gomod" ] || say "not run" "gomod is not in TOOLS_DIR"
[ -f "$here/go/$target/go.mod.in" ] || say "not run" "no Go check is defined for $target"

# The language directory: gen/TARGET-go when it exists, else gen itself.
src=$gen
[ -d "$gen/$target-go" ] && src=$gen/$target-go
[ -d "$src" ] || say "not run" "no generated directory at $gen"
mkdir -p "$work" || say "not run" "cannot create $work"
work=$(cd "$work" && pwd) src=$(cd "$src" && pwd)

# The module path is the one the generated imports name; the default is the one
# the examples use.
mod=$(grep -rhoE "\"[A-Za-z0-9./_-]+/$target(/[A-Za-z0-9./_-]*)?\"" "$src" --include='*.go' 2>/dev/null \
  | sed -n "s#^\"\(.*/$target\)\(/.*\)\{0,1\}\"\$#\1#p" | grep -v '^github.com\|^capnproto.org' | head -n 1)
[ -n "$mod" ] || mod=example.com/m/$target

proj=$work/go-$target
rm -rf "$proj"
mkdir -p "$proj" || say "not run" "cannot create $proj"
cp -R "$src"/. "$proj"/
sed "s#MODULE#$mod#" "$here/go/$target/go.mod.in" >"$proj/go.mod"
cp "$here/go/$target/go.sum" "$proj/go.sum"

export GOMODCACHE="$tools/gomod" GOPROXY=off GOFLAGS="-mod=readonly -modcacherw" GOTOOLCHAIN=local
export GOCACHE="${GOCACHE:-$work/gocache}" GOWORK=off
log=$work/go-$target.log
cmd="go build ./..."

# fail_line: the first error lines of the log, without the work path.
fail_line() { grep -m3 -e '\.go:[0-9]*:[0-9]*:\|^go: \|^package ' "$log" | sed "s#$proj/##" | cut -c1-200 | tr '\n' ' '; }

if ! (cd "$proj" && go build ./...) >"$log" 2>&1; then
  if grep -q 'module lookup disabled\|missing go.sum\|cannot find module\|GOPROXY=off' "$log"; then
    say "not run" "the module is not in TOOLS_DIR/gomod: $(fail_line)"
  fi
  say "fails" "$cmd: $(fail_line)"
fi
[ -f "$here/go/$target/main.go.in" ] || say "compiled" "$cmd"

mkdir -p "$proj/roundtrip"
sed "s#MODULE#$mod#" "$here/go/$target/main.go.in" >"$proj/roundtrip/main.go"
cmd="$cmd, go run ./roundtrip"
if (cd "$proj" && go run ./roundtrip) >"$log" 2>&1 && grep -q 'round trip ok' "$log"; then
  say "round trip" "$cmd"
fi
say "fails" "$cmd: $(tail -n 3 "$log" | cut -c1-160 | tr '\n' ' ')"
