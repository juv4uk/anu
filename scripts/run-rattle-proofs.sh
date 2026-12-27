#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
BAZEL=${BAZEL:-bazel}
cd "$ROOT/tests/verification"

shopt -s nullglob
build_files=(*/BUILD.bazel)
if ((${#build_files[@]} == 0)); then
  printf 'No executable Rattle proof packages found\n' >&2
  exit 1
fi

proved=0
rejected=0
for build_file in "${build_files[@]}"; do
  case_name=${build_file%/BUILD.bazel}
  expected_file=$case_name/expected
  if [[ ! -f $expected_file ]]; then
    printf 'Missing expected result for Rattle proof package: %s\n' "$case_name" >&2
    exit 1
  fi
  expected=$(<"$expected_file")
  if log=$("$BAZEL" build "//$case_name" --lockfile_mode=error --noshow_progress 2>&1); then
    status=0
  else
    status=$?
  fi

  if [[ $expected == prove ]]; then
    if ((status != 0)); then
      printf '%s\n' "$log" >&2
      printf 'Rattle failed to prove expected case: %s\n' "$case_name" >&2
      exit 1
    fi
    ((proved += 1))
    printf 'RATTLE-PROOF PASS case=%s expected=prove observed=proved\n' "$case_name"
  elif [[ $expected == reject ]]; then
    if ((status == 0)) || [[ $log != *"has goals that its tactic doesn't prove"* ]] || [[ $log != *"goal fails"* ]]; then
      printf '%s\n' "$log" >&2
      printf 'Rattle did not report the expected counterexample: %s\n' "$case_name" >&2
      exit 1
    fi
    function_name=$(printf '%s\n' "$log" | sed -n 's/^error: `\([^`]*\)` has goals.*/\1/p' | head -n 1)
    goal_record=$(printf '%s\n' "$log" | sed -n 's/.*goal \([^,]*\), line \([0-9][0-9]*\) :.*/\1|\2/p' | head -n 1)
    counterexample_values=$(printf '%s\n' "$log" | sed -n \
      -e 's/.*The hypotheses hold, and the goal fails, where it asks for.* at //p' \
      -e 's/^[[:space:]]*-- at //p' | sed 's/`//g' | head -n 1)
    if [[ -z $function_name || -z $goal_record || -z $counterexample_values ]]; then
      printf '%s\n' "$log" >&2
      printf 'Rattle rejection lacks a printable counterexample: %s\n' "$case_name" >&2
      exit 1
    fi
    goal_name=${goal_record%|*}
    goal_line=${goal_record#*|}
    condition=$(sed -n "${goal_line}p" "$case_name/src/lib.rt" 2>/dev/null | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')
    if [[ -z $condition ]]; then
      printf '%s\n' "$log" >&2
      printf 'Could not read the rejected condition for counterexample: %s\n' "$case_name" >&2
      exit 1
    fi
    ((rejected += 1))
    printf 'RATTLE-COUNTEREXAMPLE case=%s function=%s condition=%s goal=%s values=%s\n' \
      "$case_name" "$function_name" "$condition" "$goal_name" "$counterexample_values"
    printf 'RATTLE-PROOF PASS case=%s expected=reject observed=counterexample\n' "$case_name"
  else
    printf 'Unsupported Rattle proof expectation %s in %s\n' "$expected" "$expected_file" >&2
    exit 1
  fi
done

printf 'RATTLE-PROOF SUMMARY proved=%s rejected-with-counterexample=%s total=%s\n' \
  "$proved" "$rejected" "${#build_files[@]}"