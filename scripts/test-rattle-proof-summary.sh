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
if [[ $(<"$PWD/$case_name/expected") == prove ]]; then
  exit 0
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
for build_file in "$ROOT"/tests/verification/*/BUILD.bazel; do
  expected_file=${build_file%/BUILD.bazel}/expected
  case $(<"$expected_file") in
    prove) expected_proved=$((expected_proved + 1)) ;;
    reject) expected_rejected=$((expected_rejected + 1)) ;;
  esac
done
expected_total=$((expected_proved + expected_rejected))

assert_contains() {
  local content=$1
  local expected=$2
  if [[ $content != *"$expected"* ]]; then
    printf 'Missing expected text: %s\n' "$expected" >&2
    exit 1
  fi
}

assert_contains "$summary" "Proved: **$expected_proved**; rejected with counterexamples: **$expected_rejected**; total: **$expected_total**."
assert_contains "$summary" '[wrong](https://github.com/juv4uk/anu/blob/summary-test-sha/tests/verification/wrong/src/lib.rt#L8)'
assert_contains "$summary" 'known.args.x = 0 \| known.args.y = 1'
assert_contains "$summary" 'unavailable (not reported by pinned Rattle)'
assert_contains "$log" 'RATTLE-COUNTEREXAMPLE case=no_precondition'

printf 'RATTLE-PROOF-SUMMARY TEST PASS escaping=verified unavailable-values=verified source-links=verified\n'