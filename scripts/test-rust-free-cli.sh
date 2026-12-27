#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
temporary_directory=$(mktemp -d "${TMPDIR:-/tmp}/anu-rust-free-test.XXXXXX")
trap 'rm -rf -- "$temporary_directory"' EXIT

export PATH=/usr/bin:/bin
export ANU_BUILD_DIR=$temporary_directory/bootstrap
if command -v cargo >/dev/null 2>&1 || command -v rustc >/dev/null 2>&1; then
  printf 'Rust tools unexpectedly available in the test PATH\n' >&2
  exit 1
fi

source=$temporary_directory/program.anu
output=$temporary_directory/program
printf 'fn main() { println!("{}", 0.1 + 0.2); }\n' > "$source"

cli() {
  bash "$ROOT/scripts/anu.sh" "$@"
}

check_output=$(cli check "$source")
if [ "$check_output" != ok ]; then
  printf 'check produced unexpected output: %s\n' "$check_output" >&2
  exit 1
fi

run_output=$(cli run "$source")
if [ "$run_output" != 3/10 ]; then
  printf 'run produced unexpected output: %s\n' "$run_output" >&2
  exit 1
fi

cli build "$source" "$output"
build_output=$("$output")
if [ "$build_output" != 3/10 ]; then
  printf 'built executable produced unexpected output: %s\n' "$build_output" >&2
  exit 1
fi

printf 'Rust-free CLI check, build, and run passed\n'