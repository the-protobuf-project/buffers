#!/bin/sh
# The five ways a run reaches the tool under test. Sourced by lib.sh. Each function
# runs inside the run's work directory: proto/ (inputs), inc/ (buffers.v1 and
# google/api), out/ (output), with the run's parameter string as $1.

# proto_files: every .proto under proto/, relative to it.
proto_files() { (cd proto && find . -name '*.proto' | sed 's|^\./||' | sort); }

# host_protoc PARAMS: protoc with the plugin; PARAMS is protoc's parameter string.
host_protoc() {
  mkdir -p out
  # shellcheck disable=SC2046 # proto paths contain no blanks; splitting is intended
  set -- "$1" $(proto_files)
  p=$1; shift
  if [ -n "$p" ]; then
    protoc --plugin=protoc-gen-buffers="$BIN/protoc-gen-buffers" -I proto -I inc --buffers_opt="$p" --buffers_out=out "$@"
  else
    protoc --plugin=protoc-gen-buffers="$BIN/protoc-gen-buffers" -I proto -I inc --buffers_out=out "$@"
  fi
}

# host_buf PARAMS: buf generate; each comma-separated token is one opt: entry.
host_buf() {
  printf 'version: v2\nmodules:\n  - path: proto\n  - path: inc\n' >buf.yaml || return 1
  {
    printf 'version: v2\ninputs:\n  - directory: proto\nplugins:\n  - local: "%s/protoc-gen-buffers"\n    out: out\n' "$BIN"
    if [ -n "$1" ]; then
      printf '    opt:\n'
      oldifs=$IFS; IFS=,; set -f
      for t in $1; do printf '      - "%s"\n' "$t"; done
      IFS=$oldifs; set +f
    fi
  } >buf.gen.yaml || return 1
  buf generate --template buf.gen.yaml
}

# host_kiln PARAMS: kiln running the plugin; each token is one -C buffers.TOKEN.
host_kiln() {
  p=$1
  oldifs=$IFS; IFS=,; set -f
  set -- -I proto -I inc --emit=buffers=out
  for t in $p; do set -- "$@" -C "buffers.$t"; done
  IFS=$oldifs; set +f
  PATH="$BIN:$PATH" "$KILN" "$@" proto
}

# host_cli ARGS: the buffers CLI. An empty PATH keeps toolchains out unless the run id starts with md-.
host_cli() {
  set -f
  # shellcheck disable=SC2086 # ARGS is a blank-separated word list; globbing is off
  set -- $1
  set +f
  case $RID in
    md-*) "$BIN/buffers" "$@" ;;
    *) PATH=$PWD/nopath "$BIN/buffers" "$@" ;;
  esac
}

# host_plugin ARGS: the plugin binary itself, with nothing on stdin. What it answers
# is a CodeGeneratorResponse, shown as text, except for the version flags.
host_plugin() {
  set -f
  # shellcheck disable=SC2086 # ARGS is a blank-separated word list; globbing is off
  set -- $1
  set +f
  "$BIN/protoc-gen-buffers" "$@" >.raw || return $?
  case "${1:-}" in
    --version|-version) cat .raw ;;
    *) protoc --decode=google.protobuf.compiler.CodeGeneratorResponse google/protobuf/compiler/plugin.proto <.raw ;;
  esac
}
