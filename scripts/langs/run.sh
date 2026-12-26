#!/usr/bin/env bash
# Runs one cell with one binary and compares the two runs.

# Writes the config for one cell into DIR.
write_config() {
  local dir=$1 target=$2
  cat >"$dir/buffers.yaml" <<EOF
version: v1
proto:
  descriptor_set: $DESCRIPTORS
out: generated
lock: generated/buffers.lock
strict: ordinal:error
generate:
  - target: $target
    go_module: example.com/m/$target
EOF
}

# run_one BIN DIR TARGET LANG: runs "generate --lang" in DIR and records
# rc, out, err and files (the sorted list of generated files).
run_one() {
  local bin=$1 dir=$2 target=$3 lang=$4
  rm -rf "$dir"
  mkdir -p "$dir"
  write_config "$dir" "$target"
  (
    cd "$dir" || exit 1
    env -u GOMODCACHE -u GOFLAGS "$bin" generate --lang "$lang" >out 2>err </dev/null
    echo $? >rc
    find generated -type f 2>/dev/null | sort >files
  )
  # Two things differ between runs by themselves: the directory, and the stack
  # addresses that capnpc-java prints when it aborts. TOOLS_DIR stays out of the text.
  sed -i.bak -e "s#$dir#<dir>#g" -e "s#${TOOLS:-/nonexistent}#<tools>#g" \
    -e 's#^stack: [0-9a-f ]*$#stack: <addresses>#' "$dir/out" "$dir/err" && rm -f "$dir/out.bak" "$dir/err.bak"
}

# same_runs CELL: succeeds when both runs have one exit code, one stdout, one
# stderr, one list of files and the same bytes in them.
same_runs() {
  local c=$1 f
  for f in rc out err files; do
    cmp -s "$c/new/$f" "$c/old/$f" || return 1
  done
  if [ -d "$c/new/generated" ] || [ -d "$c/old/generated" ]; then
    diff -r "$c/new/generated" "$c/old/generated" >/dev/null 2>&1
  fi
}

# first_error DIR: the first line of the error text, or nothing.
first_error() { grep -m1 '^Error:' "$1/err" || true; }
