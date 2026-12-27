#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
mkdir -p "$ROOT/target"
temp_dir=$(mktemp -d "$ROOT/target/rattle-proof-summary-test.XXXXXX")
trap 'rm -rf "$temp_dir"' EXIT

fake_bazel=$temp_dir/bazel
summary_file=$temp_dir/summary.md
runner_log=$temp_dir/runner.log

cat > "$fake_bazel" <<'FAKE_BAZEL'
#!/usr/bin/env bash
set -euo pipefail

case_name=${2#//}
expected=$(<"$PWD/$case_name/expected")
if [[ $expected == prove ]]; then
  exit 0
elif [[ $expected == not_checked ]]; then
  case "$case_name" in
    contradictory_requires)
      printf 'error: `witness_impossible` has goals that its tactic doesn\047t prove\n'
      printf '  goal impossible-requires, line 13 : failed\n'
      printf '  The hypotheses hold, and the goal fails, where it asks for `1 < 0`, at `x = 0`\n'
      exit 1
      ;;
    uncertain_witness)
      printf 'error: `witness_bounded` has goals that its tactic doesn\047t prove\n'
      printf '  goal requirement-existence, line 8 : unproved\n'
      exit 1
      ;;
    unsupported_witness)
      printf 'The runner must not build a case with no witness evidence\n' >&2
      exit 0
      ;;
  esac
fi

function_name=half
goal_name=assert-false
goal_line=1
case "$case_name" in
  no_precondition)
    function_name=divide
    goal_name=nonzero-div-result
    goal_line=5
    ;;
  wrong)
    function_name=wrong
    goal_name=returns-then-x-y
    goal_line=8
    ;;
esac

printf "error: \`%s\` has goals that its tactic doesn't prove\n" "$function_name"
printf '  goal %s, line %s : failed\n' "$goal_name" "$goal_line"
printf '  The hypotheses hold, and the goal fails\n'
if [[ $case_name != no_precondition ]]; then
  if [[ $case_name == wrong ]]; then
    values='known.args.x = 0 | known.args.y = 1'
  else
    values='known.args.b = 0'
  fi
  printf '  The hypotheses hold, and the goal fails, where it asks for `result`, at `%s`\n' "$values"
fi
exit 1
FAKE_BAZEL
chmod +x "$fake_bazel"

BAZEL=$fake_bazel \
GITHUB_STEP_SUMMARY=$summary_file \
GITHUB_REPOSITORY=juv4uk/anu \
GITHUB_SHA=summary-test-sha \
  bash "$ROOT/scripts/run-rattle-proofs.sh" > "$runner_log"

summary=$(<"$summary_file")
log=$(<"$runner_log")
expected_proved=0
expected_rejected=0
expected_not_checked=0
for build_file in "$ROOT"/tests/verification/*/BUILD.bazel; do
  expected_file=${build_file%/BUILD.bazel}/expected
  case $(<"$expected_file") in
    prove) expected_proved=$((expected_proved + 1)) ;;
    reject) expected_rejected=$((expected_rejected + 1)) ;;
    not_checked) expected_not_checked=$((expected_not_checked + 1)) ;;
  esac
done
expected_total=$((expected_proved + expected_rejected + expected_not_checked))

assert_contains() {
  local content=$1
  local expected=$2
  if [[ $content != *"$expected"* ]]; then
    printf 'Missing expected text: %s\n' "$expected" >&2
    exit 1
  fi
}

assert_contains "$summary" "Proved: **$expected_proved**; rejected with counterexamples: **$expected_rejected**; not checked: **$expected_not_checked**; total: **$expected_total**."
assert_contains "$summary" '[wrong](https://github.com/juv4uk/anu/blob/summary-test-sha/tests/verification/wrong/src/lib.rt#L8)'
assert_contains "$summary" 'known.args.x = 0 \| known.args.y = 1'
assert_contains "$summary" 'unavailable (not reported by pinned Rattle)'
assert_contains "$summary" '[contradictory_requires](https://github.com/juv4uk/anu/blob/summary-test-sha/tests/verification/contradictory_requires/src/lib.rt#L13)'
assert_contains "$summary" 'witness_impossible could not establish the requirements'
assert_contains "$summary" 'missing-or-unsupported-witness:needs_witness'
assert_contains "$log" 'RATTLE-COUNTEREXAMPLE case=no_precondition'
assert_contains "$log" 'RATTLE-WITNESS NOT CHECKED case=contradictory_requires function=witness_impossible'
assert_contains "$log" 'RATTLE-WITNESS NOT CHECKED case=unsupported_witness reason=missing-or-unsupported-witness:needs_witness'

missing_root=$temp_dir/missing-witness-case
mkdir -p "$missing_root/missing/src"
printf 'prove\n' > "$missing_root/missing/expected"
printf 'load("@rattle//bazel:rules.bzl", "rattle_library")\n\nrattle_library(name = "missing")\n' > "$missing_root/missing/BUILD.bazel"
printf '#[total]\npub fn needs_witness(x: u32) -> u32\n    requires { x < 10 }\n{\n    x\n}\n' > "$missing_root/missing/src/lib.rt"
if BAZEL=$fake_bazel RATTLE_VERIFICATION_ROOT=$missing_root bash "$ROOT/scripts/run-rattle-proofs.sh" > "$runner_log" 2>&1; then
  printf 'A proof without a requirement witness unexpectedly passed\n' >&2
  exit 1
fi
assert_contains "$(<"$runner_log")" 'Rattle proof lacks requirement witness evidence: case=missing reason=missing-or-unsupported-witness:needs_witness'
if [[ $(<"$runner_log") == *'The runner must not build a case with no witness evidence'* ]]; then
  printf 'The proof runner invoked Bazel without witness evidence\n' >&2
  exit 1
fi

false_witness_root=$temp_dir/false-witness-case
mkdir -p "$false_witness_root/false_witness/src"
printf 'prove\n' > "$false_witness_root/false_witness/expected"
printf 'load("@rattle//bazel:rules.bzl", "rattle_library")\n\nrattle_library(name = "false_witness")\n' > "$false_witness_root/false_witness/BUILD.bazel"
printf '#[total]\npub fn needs_witness(x: u32) -> u32\n    requires { x < 10 }\n{\n    x\n}\n\n#[total]\npub fn witness_needs_witness() -> u32 {\n    0\n}\n' > "$false_witness_root/false_witness/src/lib.rt"
if BAZEL=$fake_bazel RATTLE_VERIFICATION_ROOT=$false_witness_root bash "$ROOT/scripts/run-rattle-proofs.sh" > "$runner_log" 2>&1; then
  printf 'A non-calling witness unexpectedly passed\n' >&2
  exit 1
fi
assert_contains "$(<"$runner_log")" 'Rattle proof lacks requirement witness evidence: case=false_witness reason=missing-or-unsupported-witness:needs_witness'

uncertain_root=$temp_dir/uncertain-witness-case
mkdir -p "$uncertain_root/uncertain_witness/src"
printf 'not_checked\n' > "$uncertain_root/uncertain_witness/expected"
printf 'load("@rattle//bazel:rules.bzl", "rattle_library")\n\nrattle_library(name = "uncertain_witness")\n' > "$uncertain_root/uncertain_witness/BUILD.bazel"
printf '#[total]\npub fn bounded(x: u32) -> u32\n    requires { x < 10 }\n{\n    x\n}\n\n#[total]\npub fn witness_bounded() -> u32 {\n    bounded(0)\n}\n' > "$uncertain_root/uncertain_witness/src/lib.rt"
BAZEL=$fake_bazel RATTLE_VERIFICATION_ROOT=$uncertain_root bash "$ROOT/scripts/run-rattle-proofs.sh" > "$runner_log"
assert_contains "$(<"$runner_log")" 'RATTLE-WITNESS NOT CHECKED case=uncertain_witness function=witness_bounded goal=requirement-existence reason=rattle-could-not-prove-witness'

printf 'RATTLE-PROOF-SUMMARY TEST PASS escaping=verified source-links=verified witness-status=verified missing-witness=blocked\n'