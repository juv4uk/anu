#!/usr/bin/env bash
# Зібрати й запустити файл Rattle компілятором із дослідним діалектом Checked: checked.sh програма.rt
# Тільки Linux x86-64. Перший раз сам будує перший етап компілятора з латки.
# RATTLE_ARTIFACT - тека з компілятором (типово sens/compiler/external/rattle),
# RATTLE_FORK - форк juv4uk/rattle (типово поруч із cml).
set -eu
[ $# -ge 1 ] && [ -f "$1" ] || { echo "виклик: checked.sh програма.rt [аргументи...]" >&2; exit 2; }
HERE=$(cd "$(dirname "$0")" && pwd); ROOT=$(cd "$HERE/.." && pwd); REPOS=$ROOT/../..
ART=${RATTLE_ARTIFACT:-$REPOS/sens/compiler/external/rattle}
FORK=${RATTLE_FORK:-$REPOS/rattle}
REV=c735baaf8030a3118e87fad207e5935c9be24013
C=${XDG_CACHE_HOME:-$HOME/.cache}/rattle-checked-$(cat "$HERE/dialect-checked.patch" "$ROOT/generated/listings.rt" "$0" | sha256sum | cut -c1-16)
SRC=$(realpath "$1"); shift
step_all() { # назва корінь прапорці-залежностей...
  local n=$1 root=$2 s; shift 2
  for s in interface codegen-interface object; do
    local extra=(); [ $s = object ] && extra=(--baseline)
    "$B" $s --library-crates core,os,access,heap,global,alloc,std --crate-name $n --output "$OUTDIR/$n.$s" "$@" "${extra[@]}" "$root"
  done
}
if [ ! -f "$C/ready" ]; then
  echo "будую компілятор із діалектом Checked..." >&2
  (cd "$ART" && sha256sum -c SHA256SUMS >&2)
  rm -rf "$C"; mkdir -p "$C/src" "$C/lib"
  cp "$ART/rattle" "$C/given" && chmod +x "$C/given"
  git -C "$FORK" archive $REV | tar -x -C "$C/src"
  patch -d "$C/src" -p1 < "$HERE/dialect-checked.patch" >&2
  cd "$C/src/rattle"
  # згенерований файл із проміжної збірки, щоб не будувати AnTT через Cargo (generated/README.md)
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
# CHECKED_OUT=файл: лише зібрати й покласти туди
if [ -n "${CHECKED_OUT:-}" ]; then cp "$OUTDIR/main.bin" "$CHECKED_OUT"; exit 0; fi
"$OUTDIR/main.bin" "$@"
