#!/usr/bin/env bash
# Each argument is the directory that buffers_generate wrote for one target.
# Fails when a directory is missing, has no file besides buffers.lock, or has a
# file that is empty.
set -euo pipefail

status=0
for dir in "$@"; do
  if [[ ! -d "$dir" ]]; then
    echo "missing output directory: $dir"
    status=1
    continue
  fi
  count=0
  while IFS= read -r file; do
    count=$((count + 1))
    if [[ ! -s "$file" ]]; then
      echo "empty file: $file"
      status=1
    fi
  done < <(find -L "$dir" -type f ! -name buffers.lock)
  if ((count == 0)); then
    echo "no file besides buffers.lock in $dir"
    status=1
  else
    echo "$dir: $count file(s)"
  fi
done
exit "$status"
