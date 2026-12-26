#!/bin/sh
# Tool discovery for same-output.sh. Sourced, never run.
#
# Sets HOSTS_RUN (blank-separated hosts that will run) and NOT_RUN (one
# "host (reason)" entry per line for the hosts that cannot), and KILN when a
# kiln is usable. Exits 2 (through die) when kiln is given but unusable or
# older than the minimum.

MIN_KILN=0.4.4

# version_at_least HAVE WANT: 0 when HAVE >= WANT, compared field by field as numbers.
version_at_least() {
  vi=1
  while [ "$vi" -le 3 ]; do
    vh=$(echo "$1" | cut -d. -f"$vi")
    vw=$(echo "$2" | cut -d. -f"$vi")
    vh=${vh:-0}; vw=${vw:-0}
    case "$vh$vw" in *[!0-9]*) return 1 ;; esac
    if [ "$vh" -gt "$vw" ]; then return 0; fi
    if [ "$vh" -lt "$vw" ]; then return 1; fi
    vi=$((vi + 1))
  done
  return 0
}

# find_kiln: 0 and KILN set to a usable kiln; 1 when there is none (KILN unset
# and none on PATH). A named or found kiln that is too old is refused.
find_kiln() {
  fk=${KILN:-}
  if [ -n "$fk" ]; then
    [ -x "$fk" ] || die "KILN=$fk is not an executable file"
  else
    fk=$(command -v kiln 2>/dev/null || true)
    [ -n "$fk" ] && [ -x "$fk" ] || return 1
  fi
  fv=$("$fk" --version 2>/dev/null | awk 'NR == 1 { print $NF }')
  fv=${fv%%-*}; fv=${fv%%+*}
  version_at_least "$fv" "$MIN_KILN" ||
    die "$fk is kiln ${fv:-of unknown version}; kiln $MIN_KILN or newer is required (set KILN)"
  KILN=$fk
  return 0
}

# detect_hosts OLD_BIN NEW_BIN: fills HOSTS_RUN and NOT_RUN.
detect_hosts() {
  HOSTS_RUN=""
  NOT_RUN=""
  for dh in protoc buf; do
    if command -v "$dh" >/dev/null 2>&1; then HOSTS_RUN="$HOSTS_RUN $dh"
    else NOT_RUN="$NOT_RUN$dh (not installed)
"; fi
  done
  if find_kiln; then HOSTS_RUN="$HOSTS_RUN kiln"
  else NOT_RUN="${NOT_RUN}kiln (not installed)
"; fi
  if [ -x "$1/buffers" ] && [ -x "$2/buffers" ]; then HOSTS_RUN="$HOSTS_RUN cli"
  else NOT_RUN="${NOT_RUN}cli (buffers is missing from one of the directories)
"; fi
  HOSTS_RUN=${HOSTS_RUN# }
}
