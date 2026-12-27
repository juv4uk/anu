#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 1 ]; then
  printf 'Usage: %s <new-output-directory>\n' "$0" >&2
  exit 2
fi

case "$(uname -s):$(uname -m)" in
  Linux:x86_64) ;;
  *) printf 'self-hosted bootstrap requires Linux x86-64\n' >&2; exit 2 ;;
esac

ROOT=$(cd "$(dirname "$0")/.." && pwd)
SEED=$ROOT/generated/anu-seed-linux-x86_64
if [ ! -f "$SEED" ] || [ ! -x "$SEED" ]; then
  printf 'repository compiler seed is missing or not executable: %s\n' "$SEED" >&2
  exit 2
fi

case "$1" in
  /*) OUTPUT_DIR=$1 ;;
  *) OUTPUT_DIR=$PWD/$1 ;;
esac
if [ -e "$OUTPUT_DIR" ]; then
  printf 'output directory already exists: %s\n' "$OUTPUT_DIR" >&2
  exit 2
fi
mkdir -- "$OUTPUT_DIR"

SOURCE=$OUTPUT_DIR/compiler.anu
{
  cat "$ROOT/language/compiler.anu"
  printf '\nmod __anu_default_fraction {\n'
  cat "$ROOT/lib/fraction.anu"
  printf '\n}\nuse __anu_default_fraction::Fraction;\n'
} > "$SOURCE"

is_elf() {
  [ "$(od -An -tx1 -N4 "$1" | tr -d ' \n')" = '7f454c46' ]
}

compile_generation() {
  local compiler=$1
  local output=$2
  local stage=$3
  if ! "$compiler" < "$SOURCE" > "$output"; then
    printf 'compiler failed while producing %s\n' "$stage" >&2
    exit 1
  fi
  if ! is_elf "$output"; then
    printf '%s is not a Linux ELF executable\n' "$stage" >&2
    exit 1
  fi
  chmod u+x "$output"
}

compile_generation "$SEED" "$OUTPUT_DIR/generation-one" 'generation one'
if ! cmp -s "$SEED" "$OUTPUT_DIR/generation-one"; then
  printf 'checked-in compiler seed differs from generation one\n' >&2
  exit 1
fi
compile_generation "$OUTPUT_DIR/generation-one" "$OUTPUT_DIR/generation-two" 'generation two'
compile_generation "$OUTPUT_DIR/generation-two" "$OUTPUT_DIR/generation-three" 'generation three'
compile_generation "$OUTPUT_DIR/generation-three" "$OUTPUT_DIR/generation-four" 'generation four'
compile_generation "$OUTPUT_DIR/generation-four" "$OUTPUT_DIR/generation-five" 'generation five'
if ! cmp -s "$OUTPUT_DIR/generation-one" "$OUTPUT_DIR/generation-two" \
  || ! cmp -s "$OUTPUT_DIR/generation-two" "$OUTPUT_DIR/generation-three" \
  || ! cmp -s "$OUTPUT_DIR/generation-three" "$OUTPUT_DIR/generation-four" \
  || ! cmp -s "$OUTPUT_DIR/generation-four" "$OUTPUT_DIR/generation-five"; then
  printf 'self-hosted compiler generations differ\n' >&2
  exit 1
fi

run_smoke() {
  local name=$1
  local source=$2
  local expected_output=$3
  local binary=$OUTPUT_DIR/$name
  local output=$OUTPUT_DIR/$name.output
  local expected=$OUTPUT_DIR/$name.expected

  if ! "$OUTPUT_DIR/generation-five" < "$source" > "$binary"; then
    printf 'generation five failed to compile the %s smoke program\n' "$name" >&2
    exit 1
  fi
  if ! is_elf "$binary"; then
    printf 'self-hosted %s smoke program is not a Linux ELF executable\n' "$name" >&2
    exit 1
  fi
  chmod u+x "$binary"
  if ! "$binary" > "$output"; then
    printf 'self-hosted %s smoke program failed to run\n' "$name" >&2
    exit 1
  fi
  printf '%s' "$expected_output" > "$expected"
  if ! cmp -s "$expected" "$output"; then
    printf 'self-hosted %s smoke program returned unexpected output\n' "$name" >&2
    exit 1
  fi
}

run_smoke control "$ROOT/tests/core/03-control.anu" $'120 5\n'
printf 'self-hosted program output: 120 5\n'

RATIONAL_SOURCE=$OUTPUT_DIR/default-rational.anu
{
  cat "$ROOT/tests/self-hosting/rational.anu"
  printf '\nmod __anu_default_fraction {\n'
  cat "$ROOT/lib/fraction.anu"
  printf '\n}\nuse __anu_default_fraction::Fraction;\n'
} > "$RATIONAL_SOURCE"
run_smoke rational "$RATIONAL_SOURCE" $'3/10 1/2\n18446744073709551616\n'
printf 'self-hosted rational program output verified\n'

printf 'Verified self-hosted compiler generations: %s\n' "$OUTPUT_DIR"
printf 'generation-five SHA-256: '
sha256sum "$OUTPUT_DIR/generation-five"