#!/bin/sh
# time.sh: wall time of the buffers plugin for every target and every host.
#
#   time.sh BIN_DIR CASE_DIR LABEL [RUNS]
#
# BIN_DIR   holds protoc-gen-buffers (the plugin to time).
# CASE_DIR  holds proto/ (the inputs), optionally inc/ (the include path) and
#           optionally buffers.lock (the lock state every run starts from).
#           gen-large.sh and case-examples.sh write such a directory.
# LABEL     names the tool in the output, for example "old" or "new".
# RUNS      measured runs per cell, default 11, at least 11.
#
# Environment:
#   KILN           the kiln binary, version 0.4.4 or newer (required).
#   HOSTS          hosts to time, default "kiln buf protoc".
#   TARGETS        targets to time, default "flatbuffers capnp thrift ros wire".
#   STATES         cache states of the buf and protoc cells: "cold warm"
#                  (default), "cold" or "warm". Cells that have one state
#                  ("no cache", "not used") are timed whatever STATES says.
#                  HOSTS, TARGETS and STATES together pick one cell.
#   PLUGIN_CACHE   auto (default), yes or no: whether the plugin keeps a kiln
#                  Context cache. auto looks for KILN_PLUGIN_CACHE in the
#                  plugin binary. With yes, buf and protoc are timed cold and
#                  warm; with no, once, marked "no cache".
#
# Output, on stdout: one line per (label, case, host, target, cache state),
# tab separated: label, case, host, target, cache, runs, median_ms, min_ms,
# max_ms, then the times of all runs in order, comma separated.
# Progress goes to stderr. A failing run stops the script with exit 1 and
# records nothing for it. Exit 2 on a wrong call. Needs perl, for the clock.
# Every run uses a new work directory with a new copy of the inputs and of the
# lock state. The Context cache is a directory of its own; cold means it is
# emptied before every measured run, warm means one unmeasured run filled it.
set -eu
die() { echo "time.sh: $*" >&2; exit 2; }
fail() { echo "time.sh: $*" >&2; exit 1; }

[ $# -ge 3 ] && [ $# -le 4 ] || die "usage: time.sh BIN_DIR CASE_DIR LABEL [RUNS]"
BIN=$(cd "$1" 2>/dev/null && pwd -P) || die "no such directory: $1"
CASE=$(cd "$2" 2>/dev/null && pwd -P) || die "no such directory: $2"
label=$3
runs=${4:-11}
case $runs in ''|*[!0-9]*) die "RUNS must be a number" ;; esac
[ "$runs" -ge 11 ] || die "RUNS must be 11 or more, not $runs"
[ -x "$BIN/protoc-gen-buffers" ] || die "$BIN/protoc-gen-buffers is not executable"
[ -d "$CASE/proto" ] || die "no proto/ in $CASE"
[ -n "${KILN:-}" ] && [ -x "$KILN" ] || die "set KILN to the kiln binary (0.4.4 or newer)"
command -v perl >/dev/null || die "perl is needed for the clock"
hosts=${HOSTS:-kiln buf protoc}
for h in $hosts; do
  case $h in kiln) ;; buf|protoc) command -v "$h" >/dev/null || die "$h is not on PATH" ;; *) die "unknown host $h" ;; esac
done
ver=$("$KILN" --version | sed -n 's/^kiln \([0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\).*/\1/p' | head -n 1)
[ -n "$ver" ] || die "cannot read the version of $KILN"
old=$(printf '%s\n%s\n' "$ver" 0.4.4 | sort -t. -k1,1n -k2,2n -k3,3n | head -n 1)
[ "$old" = 0.4.4 ] || die "kiln $ver is older than 0.4.4"
targets=${TARGETS:-flatbuffers capnp thrift ros wire}
for t in $targets; do
  case $t in flatbuffers|capnp|thrift|ros|wire) ;; *) die "unknown target $t" ;; esac
done
states=${STATES:-cold warm}
for s in $states; do
  case $s in cold|warm) ;; *) die "STATES is cold, warm or both" ;; esac
done
cache=${PLUGIN_CACHE:-auto}
case $cache in
  yes|no) ;;
  auto) if grep -aqF KILN_PLUGIN_CACHE "$BIN/protoc-gen-buffers"; then cache=yes; else cache=no; fi ;;
  *) die "PLUGIN_CACHE is auto, yes or no" ;;
esac

TMP=$(mktemp -d "${TMPDIR:-/tmp}/bench.XXXXXX") || die "cannot make a temp dir"
trap 'rm -rf "$TMP"' EXIT INT TERM
export LC_ALL=C TZ=UTC NO_COLOR=1
export KILN_PLUGIN_CACHE="$TMP/cache"
KDIR=$(dirname "$KILN")
casename=$(basename "$CASE")

# timed FILE CMD...: runs CMD, writes its wall time in ms to FILE, returns its status.
timed() {
  tf=$1; shift
  perl -MTime::HiRes=time -e '
    my $f = shift; my $t = time; my $r = system(@ARGV); my $e = time - $t;
    open(my $h, ">", $f) or exit 126; printf $h "%.1f\n", $e * 1000; close $h;
    exit($r == -1 ? 127 : ($r & 127) ? 128 + ($r & 127) : $r >> 8);' "$tf" "$@"
}

# prep_work WD: new inputs and lock state.
prep_work() {
  mkdir -p "$1/proto" "$1/inc" "$1/out" || fail "mkdir in $1"
  cp -R "$CASE/proto/." "$1/proto/" || fail "copy proto"
  if [ -d "$CASE/inc" ]; then cp -R "$CASE/inc/." "$1/inc/" || fail "copy inc"; fi
  if [ -f "$CASE/buffers.lock" ]; then cp "$CASE/buffers.lock" "$1/buffers.lock" || fail "copy lock"; fi
  (cd "$1/proto" && find . -name '*.proto' | sed 's|^\./||' | sort) >"$1/files" || fail "list protos"
  # Written for buf: one module for the inputs, one for the includes.
  printf 'version: v2\nmodules:\n  - path: proto\n  - path: inc\n' >"$1/buf.yaml" || fail "buf.yaml"
  printf 'version: v2\ninputs:\n  - directory: proto\nplugins:\n  - local: "%s/protoc-gen-buffers"\n    out: out\n    opt:\n      - "target=%s"\n' "$BIN" "$2" >"$1/buf.gen.yaml" || fail "buf.gen.yaml"
}

# one HOST TARGET: one run in a new work directory; sets ms.
one() {
  wd=$(mktemp -d "$TMP/w.XXXXXX") || fail "mktemp"
  prep_work "$wd" "$2"
  # shellcheck disable=SC2046 # proto paths contain no blanks; splitting is intended
  case $1 in
    protoc) set -- env "PATH=$KDIR:$PATH" protoc --plugin=protoc-gen-buffers="$BIN/protoc-gen-buffers" -I proto -I inc "--buffers_opt=target=$2" --buffers_out=out $(cat "$wd/files") ;;
    buf) set -- env "PATH=$KDIR:$PATH" buf generate --template buf.gen.yaml ;;
    kiln) set -- env "PATH=$BIN:$PATH" "$KILN" -I proto -I inc --emit=buffers=out -C "buffers.target=$2" proto ;;
  esac
  ec=0
  (cd "$wd" && timed "$wd/ms" "$@") >"$wd/stdout" 2>"$wd/stderr" </dev/null || ec=$?
  if [ "$ec" -ne 0 ]; then
    tail -n 5 "$wd/stderr" >&2
    fail "run failed with exit $ec: $label $casename $host $target $state"
  fi
  [ -n "$(find "$wd/out" -type f | head -n 1)" ] || fail "run wrote no files: $label $casename $host $target $state"
  ms=$(cat "$wd/ms") || fail "no time written"
  rm -rf "$wd"
}

# cell HOST TARGET STATE: all runs of one cell, then its line.
cell() {
  host=$1 target=$2 state=$3
  mkdir -p "$KILN_PLUGIN_CACHE"
  if [ "$state" = warm ]; then rm -rf "$KILN_PLUGIN_CACHE"; mkdir -p "$KILN_PLUGIN_CACHE"; one "$host" "$target"; fi
  times=
  i=0
  while [ "$i" -lt "$runs" ]; do
    if [ "$state" = cold ]; then rm -rf "$KILN_PLUGIN_CACHE"; mkdir -p "$KILN_PLUGIN_CACHE"; fi
    one "$host" "$target"
    times="$times $ms"
    i=$((i + 1))
  done
  # shellcheck disable=SC2086 # the times are numbers separated by blanks
  sorted=$(printf '%s\n' $times | sort -n)
  stats=$(printf '%s\n' "$sorted" | awk '{ v[NR] = $1 } END { m = (NR % 2) ? v[(NR + 1) / 2] : (v[NR / 2] + v[NR / 2 + 1]) / 2; printf "%.1f\t%.1f\t%.1f", m, v[1], v[NR] }')
  # shellcheck disable=SC2086
  list=$(printf '%s\n' $times | paste -s -d, -)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$label" "$casename" "$host" "$target" "$state" "$runs" "$stats" "$list"
  echo "time.sh: $host $target $state done" >&2
}

for target in $targets; do
  for host in $hosts; do
    if [ "$cache" = no ]; then cell "$host" "$target" "no cache"
    elif [ "$host" = kiln ]; then cell "$host" "$target" "not used"
    else for state in $states; do cell "$host" "$target" "$state"; done
    fi
  done
done
