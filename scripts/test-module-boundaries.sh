#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
CHECKER=$ROOT/scripts/check-module-boundaries.sh
POLICY=$ROOT/architecture/module-dependencies.policy

assert_contains() {
  local content=$1
  local expected=$2
  if [[ $content != *"$expected"* ]]; then
    printf 'Expected output to contain: %s\nOutput was:\n%s\n' "$expected" "$content" >&2
    exit 1
  fi
}

project_output=$(bash "$CHECKER" "$POLICY" "$ROOT/language" "$ROOT/lib")
assert_contains "$project_output" 'MODULE-BOUNDARIES PASS dependencies=649'
assert_contains "$project_output" 'MODULE-BOUNDARY ALLOW source=compiler target=system at=language/compiler.anu:21'
assert_contains "$project_output" 'MODULE-BOUNDARY ALLOW source=fraction target=system at=lib/fraction.anu:5'

allowed_output=$(bash "$CHECKER" "$POLICY" "$ROOT/tests/architecture/allowed")
assert_contains "$allowed_output" 'MODULE-BOUNDARY ALLOW source=compiler target=system at=tests/architecture/allowed/compiler.anu:1'
assert_contains "$allowed_output" 'MODULE-BOUNDARIES PASS dependencies=1'

if forbidden_output=$(bash "$CHECKER" "$POLICY" "$ROOT/tests/architecture/forbidden" 2>&1); then
  printf 'Forbidden module dependency unexpectedly passed\n%s\n' "$forbidden_output" >&2
  exit 1
fi
assert_contains "$forbidden_output" 'tests/architecture/forbidden/fraction.anu:2: forbidden module dependency: fraction -> compiler'

if unclassified_output=$(bash "$CHECKER" "$POLICY" "$ROOT/tests/architecture/unclassified" 2>&1); then
  printf 'Unclassified module dependency unexpectedly passed\n%s\n' "$unclassified_output" >&2
  exit 1
fi
assert_contains "$unclassified_output" 'tests/architecture/unclassified/compiler.anu:2: unclassified module dependency: compiler -> experimental'

printf 'MODULE-BOUNDARY-TEST PASS allow=verified forbidden=blocked unclassified=blocked source-location=verified\n'