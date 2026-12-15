#!/usr/bin/env bash

# Removes builds that Cargo did not use from the `target` directory.
#
# `rust-cache` keeps each build of a package that is still a dependency. Builds
# of old package versions thus stay in the cache, and the cache grows with each
# dependency update.
#
# Usage:
#   target-usage.sh reset   Run after the cache restore and before Cargo.
#   target-usage.sh prune   Run after the last Cargo command.
#
# `reset` sets the access time of all files to a date in the past. Cargo reads
# the fingerprint of each build that it reuses, and the file system then updates
# the access time. `prune` removes the builds that still have old access times.
# This does not work on file systems that use the `noatime` option.

set -euo pipefail
shopt -s nullglob

case "${1:-}" in
  reset)
    if [[ -d target ]]; then
      find target -type f -exec touch -a -t 200001010000 {} +
    fi
    ;;
  prune)
    kept=0
    removed=0
    # Cargo stores each build in `build/<package>/<hash>`.
    for build in target/{,*/}{debug,release}/build/*/*/; do
      if [[ -n "$(find "$build" -type f -atime -365 -print -quit)" ]]; then
        kept=$((kept + 1))
      else
        rm -r "$build"
        removed=$((removed + 1))
      fi
    done
    echo "Kept $kept builds and removed $removed unused builds"
    ;;
  *)
    echo "Usage: $0 reset|prune" >&2
    exit 1
    ;;
esac
