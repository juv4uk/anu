#!/usr/bin/env bash
# Build and run one Rattle file without proofs: rattle.sh program.rt [args...]
# Linux x86-64 only (use WSL on Windows). The compiler comes from sens and the library comes from the juv4uk/rattle fork.
set -eu
[ $# -ge 1 ] && [ -f "$1" ] || { echo "виклик: rattle.sh програма.rt [аргументи...]" >&2; exit 2; }
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/.." && pwd)
REPOS=$ROOT/../..
REV=c735baaf8030a3118e87fad207e5935c9be24013
C=${XDG_CACHE_HOME:-$HOME/.cache}/rattle-$REV
if [ ! -f "$C/ready" ]; then
  ART=$REPOS/sens/compiler/external/rattle
  (cd "$ART" && sha256sum -c SHA256SUMS >&2)
  mkdir -p "$C"
  cp "$ART/rattle" "$C/compiler" && chmod +x "$C/compiler"
  git -C "$REPOS/rattle" archive "$REV" rattle/library | tar -x -C "$C"
  touch "$C/ready"
fi
SRC=$(realpath "$1"); shift
L=$C/rattle/library; OUT=$(mktemp -d); trap 'rm -rf "$OUT"' EXIT
"$C/compiler" build --unproved --crate-name main --output "$OUT/main" \
  --library-crates core,os,access,heap,global,alloc,std \
  "core=$L/core/src/lib.rt" "os=$L/os/src/lib.rt,core" "access=$L/access/src/lib.rt,core,os" \
  "heap=$L/heap/src/lib.rt,core,access,os" "global=$L/global/src/lib.rt,core" \
  "alloc=$L/alloc/src/lib.rt,core,global" "std=$L/std/src/lib.rt,core,access,alloc,global,heap,os" \
  "main=$SRC,core,std"
"$OUT/main" "$@"
