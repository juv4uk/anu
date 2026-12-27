#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 2 ]; then
  printf 'Usage: %s <anu-compiler-seed> <new-output-directory>\n' "$0" >&2
  exit 2
fi

case "$(uname -s):$(uname -m)" in
  Linux:x86_64) ;;
  *) printf 'self-hosted bootstrap requires Linux x86-64\n' >&2; exit 2 ;;
esac

ROOT=$(cd "$(dirname "$0")/.." && pwd)
SEED=$(realpath -- "$1")
if [ ! -f "$SEED" ] || [ ! -x "$SEED" ]; then
  printf 'compiler seed must be an executable file: %s\n' "$1" >&2
  exit 2
fi

case "$2" in
  /*) OUTPUT_DIR=$2 ;;
  *) OUTPUT_DIR=$PWD/$2 ;;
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
compile_generation "$OUTPUT_DIR/generation-one" "$OUTPUT_DIR/generation-two" 'generation two'
if ! cmp -s "$OUTPUT_DIR/generation-one" "$OUTPUT_DIR/generation-two"; then
  printf 'self-hosted compiler generations differ\n' >&2
  exit 1
fi

printf 'Verified self-hosted compiler generations: %s\n' "$OUTPUT_DIR"
sha256sum "$OUTPUT_DIR/generation-two"