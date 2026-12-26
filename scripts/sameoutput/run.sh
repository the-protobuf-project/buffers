#!/bin/sh
# One run of one build for same-output.sh. Sourced, never run. Uses the host
# functions of scripts/baseline/hosts.sh and the collect and scrub helpers of
# scripts/baseline/lib.sh, so a run here is the kind of run the baseline records.

# write_config DIR TARGET: the buffers.yaml the buffers CLI reads for one target.
write_config() {
  printf 'version: v1\nproto:\n  paths: [proto]\n  imports: [inc]\nout: out\nlock: buffers.lock\ngenerate:\n  - target: %s\n' \
    "$2" >"$1/buffers.yaml" || die "cannot write buffers.yaml"
}

# host_buf PARAMS replaces the baseline's: the same files, plus "strategy: all". buf
# otherwise starts one plugin per directory in parallel and cancels the others when
# one fails, so a failing run ends differently from one run to the next ("signal:
# killed", "context canceled", a lock written or not) and no two runs of one build
# agree. With one plugin call, as protoc and kiln make, a run is repeatable.
host_buf() {
  printf 'version: v2\nmodules:\n  - path: proto\n  - path: inc\n' >buf.yaml || return 1
  {
    printf 'version: v2\ninputs:\n  - directory: proto\nplugins:\n  - local: "%s/protoc-gen-buffers"\n    out: out\n    strategy: all\n' "$BIN"
    printf '    opt:\n'
    oldifs=$IFS; IFS=,; set -f
    for t in $1; do printf '      - "%s"\n' "$t"; done
    IFS=$oldifs; set +f
  } >buf.gen.yaml || return 1
  buf generate --template buf.gen.yaml
}

# one_space: writes a no-break space after "proto:" as a plain one. protobuf-go picks
# one of the two from a hash of the program file, so two builds of the same v0.2.4
# sources can print different ones. The recorded baseline stays strict: it has one build.
one_space() { LC_ALL=C sed "s/proto:$(printf '\302\240')/proto: /g"; }

# run_side BIN_DIR ROOT TARGET HOST RESULT_DIR: runs the build in BIN_DIR on a
# fresh copy of ROOT and records exit, stdout, stderr, files/ and lock.after
# below RESULT_DIR. ROOT's parent may hold a buffers.lock, the starting state.
run_side() {
  # BIN and RID are read by the host functions
  # shellcheck disable=SC2034
  BIN=$1; rs_root=$2; rs_target=$3; rs_host=$4; rs_rd=$5
  # shellcheck disable=SC2034
  RID=same-output
  wd=$(mktemp -d "$TMP/w.XXXXXX") || die "mktemp"
  wd=$(cd "$wd" && pwd -P)
  mkdir -p "$wd/proto" "$wd/nopath" || die "mkdir in $wd"
  cp -R "$rs_root/." "$wd/proto/" || die "copy $rs_root"
  cp -R "$DATA/include" "$wd/inc" || die "copy include"
  if [ -f "$rs_root/../buffers.lock" ]; then cp "$rs_root/../buffers.lock" "$wd/buffers.lock" || die "copy lock"; fi
  write_config "$wd" "$rs_target"
  case $rs_host in
    cli) rs_arg=generate ;;
    *) rs_arg="target=$rs_target,lock=buffers.lock" ;;
  esac
  ec=0
  (cd "$wd" && "host_$rs_host" "$rs_arg") >"$wd/.stdout" 2>"$wd/.stderr" </dev/null || ec=$?
  mkdir -p "$rs_rd" || die "mkdir $rs_rd"
  echo "$ec" >"$rs_rd/exit" || die "write exit"
  scrub <"$wd/.stderr" | one_space >"$rs_rd/stderr" || die "write stderr"
  scrub <"$wd/.stdout" >"$rs_rd/stdout" || die "write stdout"
  collect "$wd" "$rs_rd"
  rm -rf "$wd"
}
