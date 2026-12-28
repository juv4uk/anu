#!/usr/bin/env bash
# Build and run one Rattle file without proofs: rattle.sh program.rt [args...]
# Linux x86-64 only (use WSL on Windows). Uses the pinned juv4uk/anu-rattle release and source.
set -eu
[ $# -ge 1 ] && [ -f "$1" ] || { echo "Usage: rattle.sh <program.rt> [args...]" >&2; exit 2; }
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/.." && pwd)
RATTLE_SOURCE=${RATTLE_SOURCE:-$ROOT/rattle-source}
export RATTLE_SOURCE
. "$HERE/rattle-toolchain.sh"
anu_rattle_toolchain "$ROOT"
SRC=$(realpath "$1"); shift
L=$RATTLE_LIBRARY; OUT=$(mktemp -d); trap 'rm -rf "$OUT"' EXIT
"$RATTLE_COMPILER" build --unproved --crate-name main --output "$OUT/main" \
  --library-crates core,os,access,heap,global,alloc,std \
  "core=$L/core/src/lib.rt" "os=$L/os/src/lib.rt,core" "access=$L/access/src/lib.rt,core,os" \
  "heap=$L/heap/src/lib.rt,core,access,os" "global=$L/global/src/lib.rt,core" \
  "alloc=$L/alloc/src/lib.rt,core,global" "std=$L/std/src/lib.rt,core,access,alloc,global,heap,os" \
  "main=$SRC,core,std"
"$OUT/main" "$@"
