#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -lt 1 ] || [ "$#" -gt 3 ]; then
  printf 'Usage: %s <new-output-directory> [seed-compiler] [--refresh-repository-seed]\n' "$0" >&2
  exit 2
fi

case "$(uname -s):$(uname -m)" in
  Linux:x86_64) ;;
  *) printf 'self-hosted bootstrap requires Linux x86-64\n' >&2; exit 2 ;;
esac

ROOT=$(cd "$(dirname "$0")/.." && pwd)
USE_REPO_SEED=1
REFRESH_REPO_SEED=0
if [ "$#" -ge 2 ] && [ "$2" != '--refresh-repository-seed' ]; then
  USE_REPO_SEED=0
  case "$2" in
    /*) SEED=$2 ;;
    *) SEED=$ROOT/$2 ;;
  esac
else
  SEED=$ROOT/generated/anu-seed-linux-x86_64
fi
if [ "${2:-}" = '--refresh-repository-seed' ] || [ "${3:-}" = '--refresh-repository-seed' ]; then
  USE_REPO_SEED=0
  REFRESH_REPO_SEED=1
fi
if [ "$#" -eq 3 ] && [ "$3" != '--refresh-repository-seed' ]; then
  printf 'Usage: %s <new-output-directory> [seed-compiler] [--refresh-repository-seed]\n' "$0" >&2
  exit 2
fi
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
  # Each line "mod name;" becomes the module in language/name.anu.
  awk -v dir="$ROOT/language" '/^mod [a-z_]+;\r?$/ { name = $2; sub(/;.*/, "", name); print "mod " name " {"; while ((getline line < (dir "/" name ".anu")) > 0) print line; print "}"; next } { print }' "$ROOT/language/compiler.anu"
  printf '\nmod __anu_default_fraction {\n'
  cat "$ROOT/lib/fraction.anu"
  printf '\n}\nuse crate::__anu_default_fraction::Fraction;\n'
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
if [ "$USE_REPO_SEED" -eq 1 ] && ! cmp -s "$SEED" "$OUTPUT_DIR/generation-one"; then
  printf 'checked-in compiler seed differs from generation one\n' >&2
  exit 1
fi
compile_generation "$OUTPUT_DIR/generation-one" "$OUTPUT_DIR/generation-two" 'generation two'
compile_generation "$OUTPUT_DIR/generation-two" "$OUTPUT_DIR/generation-three" 'generation three'
compile_generation "$OUTPUT_DIR/generation-three" "$OUTPUT_DIR/generation-four" 'generation four'
compile_generation "$OUTPUT_DIR/generation-four" "$OUTPUT_DIR/generation-five" 'generation five'
compile_generation "$OUTPUT_DIR/generation-five" "$OUTPUT_DIR/generation-six" 'generation six'
compile_generation "$OUTPUT_DIR/generation-six" "$OUTPUT_DIR/generation-seven" 'generation seven'
if [ "$REFRESH_REPO_SEED" -eq 1 ]; then
  if ! cmp -s "$OUTPUT_DIR/generation-two" "$OUTPUT_DIR/generation-three" \
    || ! cmp -s "$OUTPUT_DIR/generation-three" "$OUTPUT_DIR/generation-four" \
    || ! cmp -s "$OUTPUT_DIR/generation-four" "$OUTPUT_DIR/generation-five" \
    || ! cmp -s "$OUTPUT_DIR/generation-five" "$OUTPUT_DIR/generation-six" \
    || ! cmp -s "$OUTPUT_DIR/generation-six" "$OUTPUT_DIR/generation-seven"; then
    printf 'compiler generations two through seven differ; repository seed was not updated\n' >&2
    exit 1
  fi
else
  if ! cmp -s "$OUTPUT_DIR/generation-one" "$OUTPUT_DIR/generation-two" \
    || ! cmp -s "$OUTPUT_DIR/generation-two" "$OUTPUT_DIR/generation-three" \
    || ! cmp -s "$OUTPUT_DIR/generation-three" "$OUTPUT_DIR/generation-four" \
    || ! cmp -s "$OUTPUT_DIR/generation-four" "$OUTPUT_DIR/generation-five" \
    || ! cmp -s "$OUTPUT_DIR/generation-five" "$OUTPUT_DIR/generation-six" \
    || ! cmp -s "$OUTPUT_DIR/generation-six" "$OUTPUT_DIR/generation-seven"; then
    printf 'self-hosted compiler generations differ\n' >&2
    exit 1
  fi
fi

run_smoke() {
  local name=$1
  local source=$2
  local expected_output=$3
  local input_text=${4-}
  local working_directory=${5-}
  local binary=$OUTPUT_DIR/$name
  local output=$OUTPUT_DIR/$name.output
  local expected=$OUTPUT_DIR/$name.expected

  if ! "$OUTPUT_DIR/generation-seven" < "$source" > "$binary"; then
    printf 'generation seven failed to compile the %s smoke program\n' "$name" >&2
    exit 1
  fi
  if ! is_elf "$binary"; then
    printf 'self-hosted %s smoke program is not a Linux ELF executable\n' "$name" >&2
    exit 1
  fi
  chmod u+x "$binary"
  if [ -n "$working_directory" ]; then
    if ! (cd -- "$working_directory" && "$binary" > "$output"); then
      printf 'self-hosted %s smoke program failed to run\n' "$name" >&2
      exit 1
    fi
  elif [ "$#" -ge 4 ]; then
    if ! printf '%s' "$input_text" | "$binary" > "$output"; then
      printf 'self-hosted %s smoke program failed to run\n' "$name" >&2
      exit 1
    fi
  elif ! "$binary" > "$output"; then
    printf 'self-hosted %s smoke program failed to run\n' "$name" >&2
    exit 1
  fi
  printf '%s' "$expected_output" > "$expected"
  if ! cmp -s "$expected" "$output"; then
    printf 'self-hosted %s smoke program returned unexpected output\n' "$name" >&2
    printf 'expected bytes:' >&2
    printf '%s' "$expected_output" | od -An -tx1 >&2
    printf 'actual bytes:' >&2
    od -An -tx1 "$output" >&2
    exit 1
  fi
  if { [ "$name" = avx2-fill ] || [ "$name" = avx2-array-copy ]; } \
    && command -v qemu-x86_64 >/dev/null 2>&1; then
    local scalar_output=$OUTPUT_DIR/$name.scalar.output
    if ! qemu-x86_64 -cpu qemu64,-avx,-avx2,-xsave "$binary" > "$scalar_output"; then
      printf 'self-hosted %s scalar-fallback smoke program failed to run\n' "$name" >&2
      exit 1
    fi
    if ! cmp -s "$expected" "$scalar_output"; then
      printf 'self-hosted %s scalar fallback returned unexpected output\n' "$name" >&2
      exit 1
    fi
    rm -- "$scalar_output"
    printf '%s scalar fallback output verified\n' "$name"
  fi
}

run_reject() {
  local name=$1
  local source=$2
  local expected_error=$3
  local binary=$OUTPUT_DIR/$name
  local output=$OUTPUT_DIR/$name.output
  local error=$OUTPUT_DIR/$name.error

  if ! "$OUTPUT_DIR/generation-seven" < "$source" > "$binary"; then
    printf 'generation seven failed to compile the %s rejection program\n' "$name" >&2
    exit 1
  fi
  if ! is_elf "$binary"; then
    printf 'self-hosted %s rejection program is not a Linux ELF executable\n' "$name" >&2
    exit 1
  fi
  chmod u+x "$binary"
  if "$binary" > "$output" 2> "$error"; then
    printf 'self-hosted %s rejection program unexpectedly succeeded\n' "$name" >&2
    exit 1
  fi
  if [ -s "$output" ] || ! grep -Fq "$expected_error" "$error"; then
    printf 'self-hosted %s rejection program returned an unexpected failure\n' "$name" >&2
    exit 1
  fi
  printf '%s expected failure verified\n' "$name"
}

run_smoke signed-division "$ROOT/tests/rattle/division_remainder.anu" $'-3\n-2\n'
run_smoke avx2-fill "$ROOT/tests/self-hosting/avx2-fill.anu" $'12345 12345 12345 12345 12345\n'
run_smoke avx2-array-copy "$ROOT/tests/self-hosting/avx2-array-copy.anu" $'209865\n'
run_smoke control "$ROOT/tests/core/03-control.anu" $'120 5\n'
run_smoke read-stdin-small "$ROOT/tests/semantics/8-read-stdin.anu" $'3 97\n' 'abc'
run_smoke read-file "$ROOT/tests/self-hosting/read-file.anu" $'file read ok\n'
run_smoke write-file "$ROOT/tests/self-hosting/write-file.anu" $'file write ok\n' '' "$OUTPUT_DIR"
run_smoke read-some-small "$ROOT/tests/semantics/8-read-some.anu" $'3 97\n' 'abcde'
run_smoke write-buffer-small "$ROOT/tests/self-hosting/write-buffer-small.anu" $'Anu\n'
run_reject write-buffer-overflow "$ROOT/tests/self-hosting/write-buffer-overflow.anu" 'out of'
run_reject read-file-overflow "$ROOT/tests/self-hosting/read-file-overflow.anu" 'assertion failed'
run_reject read-file-unterm "$ROOT/tests/self-hosting/read-file-unterm.anu" 'assertion failed'
run_reject read-file-missing "$ROOT/tests/self-hosting/read-file-missing.anu" 'assertion failed'
run_reject write-file-overflow "$ROOT/tests/self-hosting/write-file-overflow.anu" 'out of'
run_reject write-file-unterm "$ROOT/tests/self-hosting/write-file-unterm.anu" 'assertion failed'
printf 'self-hosted program output: 120 5\n'

RATIONAL_SOURCE=$OUTPUT_DIR/default-rational.anu
{
  cat "$ROOT/tests/self-hosting/rational.anu"
  printf '\nmod __anu_default_fraction {\n'
  cat "$ROOT/lib/fraction.anu"
  printf '\n}\nuse crate::__anu_default_fraction::Fraction;\n'
} > "$RATIONAL_SOURCE"
run_smoke rational "$RATIONAL_SOURCE" $'3/10 1/2\n18446744073709551616\n'
printf 'self-hosted rational program output verified\n'

if [ "$REFRESH_REPO_SEED" -eq 1 ]; then
  TEMP_SEED=$ROOT/generated/.anu-seed-linux-x86_64.tmp.$$
  cp -- "$OUTPUT_DIR/generation-two" "$TEMP_SEED"
  chmod u+x "$TEMP_SEED"
  mv -f -- "$TEMP_SEED" "$ROOT/generated/anu-seed-linux-x86_64"
  printf 'updated checked-in compiler seed from the stable generation-two-to-seven output; run bootstrap again without this option to verify the refreshed seed\n'
fi

printf 'Verified self-hosted compiler generations: %s\n' "$OUTPUT_DIR"
printf 'generation-seven SHA-256: '
sha256sum "$OUTPUT_DIR/generation-seven"