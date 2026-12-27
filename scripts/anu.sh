#!/usr/bin/env bash
set -euo pipefail

export LC_ALL=C

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
BUILD_DIR=${ANU_BUILD_DIR:-$ROOT/target/anu-self-hosted-cli}
case "$BUILD_DIR" in
  /*) ;;
  *) BUILD_DIR=$PWD/$BUILD_DIR ;;
esac
COMPILER=$BUILD_DIR/generation-two

case "$(uname -s):$(uname -m)" in
  Linux:x86_64) ;;
  *) printf 'the Rust-free CLI currently requires Linux x86-64\n' >&2; exit 2 ;;
esac

usage() {
  printf 'Anu self-hosted compiler\n\nUsage:\n  anu help\n  anu check <source.anu>\n  anu build <source.anu> <output>\n  anu run <source.anu>\n  anu <source.anu>\n'
}

if [ "$#" -eq 0 ] || [ "$1" = help ] || [ "$1" = --help ] || [ "$1" = -h ]; then
  usage
  exit 0
fi

action=$1
case "$action" in
  check)
    if [ "$#" -ne 2 ]; then
      printf 'invalid arguments; run `anu help`\n' >&2
      exit 2
    fi
    source_path=$2
    ;;
  build)
    if [ "$#" -ne 3 ]; then
      printf 'invalid arguments; run `anu help`\n' >&2
      exit 2
    fi
    source_path=$2
    output_path=$3
    ;;
  run)
    if [ "$#" -ne 2 ]; then
      printf 'invalid arguments; run `anu help`\n' >&2
      exit 2
    fi
    source_path=$2
    ;;
  *)
    if [ "$#" -ne 1 ]; then
      printf 'unknown command; run `anu help`\n' >&2
      exit 2
    fi
    action=run
    source_path=$1
    ;;
esac

if [ ! -x "$COMPILER" ]; then
  if [ -e "$BUILD_DIR" ]; then
    printf 'Anu compiler build directory exists but has no executable compiler: %s\n' "$BUILD_DIR" >&2
    exit 1
  fi
  mkdir -p "$(dirname "$BUILD_DIR")"
  bash "$ROOT/scripts/bootstrap-self-hosted.sh" "$BUILD_DIR" >&2
fi

if [ "${#source_path}" -gt 4096 ]; then
  printf 'argument path exceeds 4096 bytes\n' >&2
  exit 1
fi
if [ "$action" = build ] && [ "${#output_path}" -gt 4096 ]; then
  printf 'argument path exceeds 4096 bytes\n' >&2
  exit 1
fi
if [ ! -f "$source_path" ]; then
  printf 'cannot read %s: not a regular file\n' "$source_path" >&2
  exit 1
fi
source_size=$(wc -c < "$source_path")
if [ "$source_size" -gt 262144 ]; then
  printf 'source exceeds 262144 bytes\n' >&2
  exit 1
fi

temporary_directory=$(mktemp -d "${TMPDIR:-/tmp}/anu-cli.XXXXXX")
trap 'rm -rf -- "$temporary_directory"' EXIT
compiled=$temporary_directory/program

if ! {
  cat -- "$source_path"
  printf '\nmod __anu_default_fraction {\n'
  cat -- "$ROOT/lib/fraction.anu"
  printf '\n}\nuse __anu_default_fraction::Fraction;\n'
} | "$COMPILER" > "$compiled"; then
  exit 1
fi

output_size=$(wc -c < "$compiled")
if [ "$output_size" -gt 262144 ]; then
  printf 'compiler output exceeds 262144 bytes\n' >&2
  exit 1
fi
if [ "$(od -An -tx1 -N4 "$compiled" | tr -d ' \n')" != 7f454c46 ]; then
  printf 'compiler did not emit a Linux ELF executable\n' >&2
  exit 1
fi
chmod u+x "$compiled"

case "$action" in
  check)
    printf 'ok\n'
    ;;
  build)
    mv -f -- "$compiled" "$output_path"
    ;;
  run)
    if "$compiled"; then
      exit 0
    else
      status=$?
      exit "$status"
    fi
    ;;
esac