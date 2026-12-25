#!/bin/sh
# Shared by record-baseline.sh and diff-baseline.sh. Sourced, never run.
#
# One run = one line of testdata/_baseline/cases/NAME/runs:  RUNID HOST PARAMS
# It is executed in a fresh work directory and written, in the layout of
# expected/NAME/RUNID, below an output root: files/ stderr [stdout] exit [lock.after].

die() { echo "baseline: $*" >&2; exit 2; }

# init_env BIN_DIR: sets BIN REPO DATA TMP and checks every tool a run needs.
init_env() {
  BIN=$(cd "$1" 2>/dev/null && pwd -P) || die "no such directory: $1"
  [ -x "$BIN/protoc-gen-buffers" ] || die "$BIN/protoc-gen-buffers is not executable"
  [ -x "$BIN/buffers" ] || die "$BIN/buffers is not executable"
  REPO=$(cd "$HERE/.." && pwd -P)
  DATA=$REPO/testdata/_baseline
  [ -d "$DATA/cases" ] || die "no cases in $DATA"
  [ -n "${KILN:-}" ] && [ -x "$KILN" ] || die "set KILN to the kiln 0.4.4 binary"
  command -v protoc >/dev/null || die "protoc is not on PATH"
  command -v buf >/dev/null || die "buf is not on PATH"
  TMP=$(mktemp -d "${TMPDIR:-/tmp}/baseline.XXXXXX") || die "cannot make a temp dir"
  TMP=$(cd "$TMP" && pwd -P)
  export LC_ALL=C TZ=UTC NO_COLOR=1
}

all_cases() { (cd "$DATA/cases" && ls) || die "cannot list cases"; }

# run_cases OUTROOT CASE...: every run of every case, recorded below OUTROOT/CASE/RUNID.
run_cases() {
  oroot=$1; shift
  for c in "$@"; do
    [ -f "$DATA/cases/$c/runs" ] || die "no such case: $c"
    while read -r rid host params; do
      case $rid in ''|'#'*) continue ;; esac
      run_one "$oroot" "$c" "$rid" "$host" "$params"
    done <"$DATA/cases/$c/runs"
  done
}

# prep_work CASE RUNID WD: inputs, shared includes, case files and the run's own files.
prep_work() {
  cdir=$DATA/cases/$1
  mkdir -p "$3/proto" "$3/nopath" || die "mkdir in $3"
  cp -R "$DATA/include" "$3/inc" || die "copy include"
  if [ -f "$cdir/link" ]; then
    while read -r src dst; do
      if [ -d "$REPO/$src" ]; then
        mkdir -p "$3/$dst" || die "link $src"
        cp -R "$REPO/$src/." "$3/$dst/" || die "link $src"
      else cp "$REPO/$src" "$3/$dst" || die "link $src"; fi
    done <"$cdir/link"
  fi
  if [ -d "$cdir/proto" ]; then cp -R "$cdir/proto/." "$3/proto/" || die "copy proto"; fi
  if [ -d "$cdir/files" ]; then cp -R "$cdir/files/." "$3/" || die "copy files"; fi
  if [ -d "$cdir/files.$2" ]; then cp -R "$cdir/files.$2/." "$3/" || die "copy files.$2"; fi
  if [ -f "$3/.rm" ]; then while read -r p; do rm -rf "${3:?}/$p"; done <"$3/.rm"; rm -f "$3/.rm"; fi
}

# scrub: machine paths in a stream become placeholders.
scrub() {
  sed -e "s|$wd|@WORK@|g" -e "s|${wd#/private}|@WORK@|g" -e "s|$BIN|@BIN@|g" \
      -e "s|$REPO|@REPO@|g" -e "s|$KILN|@KILN@|g" -e "s|$TMP|@TMP@|g"
}

# run_one OUTROOT CASE RUNID HOST PARAMS
run_one() {
  oroot=$1 c=$2 RID=$3 host=$4 params=$5
  [ "$params" = - ] && params=
  case $host in protoc|buf|kiln|cli|plugin) ;; *) die "$c/$RID: unknown host $host" ;; esac
  wd=$(mktemp -d "$TMP/w.XXXXXX") || die "mktemp"; wd=$(cd "$wd" && pwd -P)
  prep_work "$c" "$RID" "$wd"
  ec=0
  (cd "$wd" && "host_$host" "$params") >"$wd/.stdout" 2>"$wd/.stderr" </dev/null || ec=$?
  rd=$oroot/$c/$RID; mkdir -p "$rd" || die "mkdir $rd"
  echo "$ec" >"$rd/exit" || die "write exit"
  scrub <"$wd/.stderr" >"$rd/stderr" || die "write stderr"
  if [ -s "$wd/.stdout" ]; then scrub <"$wd/.stdout" >"$rd/stdout" || die "write stdout"; fi
  collect "$wd" "$rd"
  rm -rf "$wd"
}

# collect WD RD: the files a run wrote, and the ledger it left behind.
collect() {
  if [ -d "$1/out" ]; then
    (cd "$1/out" && find . -type f -print | sort) | while IFS= read -r f; do
      mkdir -p "$2/files/$(dirname "$f")" && cp "$1/out/$f" "$2/files/$f" || exit 1
    done || die "collect files of $2"
  fi
  case $RID in
    init*)
      if [ -f "$1/buffers.yaml" ]; then
        mkdir -p "$2/files" || die "collect init"
        cp "$1/buffers.yaml" "$2/files/buffers.yaml" || die "collect init"
      fi ;;
  esac
  if [ -f "$1/buffers.lock" ]; then cp "$1/buffers.lock" "$2/lock.after" || die "collect lock"; fi
}

# shellcheck disable=SC1091 # sourced helper; shellcheck checks it as an input of its own
. "$HERE/baseline/hosts.sh"
