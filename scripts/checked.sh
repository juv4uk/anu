#!/usr/bin/env bash
# Build and run a Rattle file with the experimental Checked dialect: checked.sh program.rt
# Linux x86-64 only. On the first run, build the compiler bootstrap stage from the patch.
# RATTLE_ARTIFACT is the compiler directory (default: sens/compiler/external/rattle),
# RATTLE_FORK is the juv4uk/rattle checkout (default: next to the Anu repository).
set -eu
[ $# -ge 1 ] && [ -f "$1" ] || { echo "Usage: checked.sh <program.rt> [args...]" >&2; exit 2; }
HERE=$(cd "$(dirname "$0")" && pwd); ROOT=$(cd "$HERE/.." && pwd); REPOS=$ROOT/../..
ART=${RATTLE_ARTIFACT:-$REPOS/sens/compiler/external/rattle}
FORK=${RATTLE_FORK:-$REPOS/rattle}
REV=c735baaf8030a3118e87fad207e5935c9be24013
C=${XDG_CACHE_HOME:-$HOME/.cache}/rattle-checked-$(cat "$HERE/dialect-checked.patch" "$ROOT/generated/listings.rt" "$0" | sha256sum | cut -c1-16)
SRC=$(realpath "$1"); shift
step_all() { # name root dependency-flags...
  local n=$1 root=$2 s; shift 2
  for s in interface codegen-interface object; do
    local extra=(); [ $s = object ] && extra=(--baseline)
    "$B" $s --library-crates core,os,access,heap,global,alloc,std --crate-name $n --output "$OUTDIR/$n.$s" "$@" "${extra[@]}" "$root"
  done
}
if [ ! -f "$C/ready" ]; then
  echo "Building the compiler with the Checked dialect..." >&2
  (cd "$ART" && sha256sum -c SHA256SUMS >&2)
  rm -rf "$C"; mkdir -p "$C/src" "$C/lib"
  cp "$ART/rattle" "$C/given" && chmod +x "$C/given"
  git -C "$FORK" archive $REV | tar -x -C "$C/src"
  patch -d "$C/src" -p1 < "$HERE/dialect-checked.patch" >&2
  cd "$C/src/rattle"
  # Use the generated file from the intermediate build instead of building AnTT with Cargo (see generated/README.md).
  mkdir -p build/stage1 build/compiler/backend/abi/tables/listings/src build/compiler/cli/source-hash/src
  cp "$ROOT/generated/listings.rt" build/compiler/backend/abi/tables/listings/src/lib.rt
  set +u; source bootstrap/steps.sh; set -u
  hash_compiler | compiler/cli/source-hash/quote.sh > build/compiler/cli/source-hash/src/lib.rt
  { compile "$C/given" build/stage1 compiler/cli/bootstrap; link "$C/given" build/stage1 bootstrap; } >&2
  B=$PWD/build/stage1/bootstrap
  for crate in $(crates library/std); do
    for s in object interface codegen-interface; do source_step "$B" "$C/lib" "$crate" $s >&2; done
  done
  cp "$B" "$C/compiler"; touch "$C/ready"
fi
B=$C/compiler; OUTDIR=$(mktemp -d); trap 'rm -rf "$OUTDIR"' EXIT
L=$C/lib
step_all main "$SRC" --interface "$L/core.interface" --codegen-interface "$L/core.codegen-interface" \
  --interface "$L/std.interface" --codegen-interface "$L/std.codegen-interface"
"$B" link --library-crates core,os,access,heap,global,alloc,std --crate-name main --output "$OUTDIR/main.bin" --unproved \
  "$L"/{core,os,access,global,alloc,heap,std}.object "$OUTDIR/main.object"
chmod +x "$OUTDIR/main.bin"
# CHECKED_OUT=FILE: build only and write the artifact there.
if [ -n "${CHECKED_OUT:-}" ]; then cp "$OUTDIR/main.bin" "$CHECKED_OUT"; exit 0; fi
"$OUTDIR/main.bin" "$@"
