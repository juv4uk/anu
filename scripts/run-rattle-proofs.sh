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
summary_rows=()

summary_cell() {
  local value=$1
  value=${value//$'\r'/}
  value=${value//$'\n'/ }
  value=${value//|/\\|}
  printf '%s' "$value"
}

summary_source_link() {
  local case_name=$1
  local line=${2:-}
  local path="tests/verification/$case_name/src/lib.rt"
  local url
  if [[ -n $line ]]; then
    path+="#L$line"
  fi
  url=$path
  if [[ -n ${GITHUB_REPOSITORY:-} && -n ${GITHUB_SHA:-} ]]; then
    url="https://github.com/$GITHUB_REPOSITORY/blob/$GITHUB_SHA/$path"
  fi
  printf '[%s](%s)' "$(summary_cell "$case_name")" "$url"
}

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
    summary_rows+=("| $(summary_source_link "$case_name") | Proved | — |")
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
    if [[ -z $function_name || -z $goal_record ]]; then
      printf '%s\n' "$log" >&2
      printf 'Rattle rejection lacks a printable counterexample: %s\n' "$case_name" >&2
      exit 1
    fi
    if [[ -z $counterexample_values ]]; then
      counterexample_values='unavailable (not reported by pinned Rattle)'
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
    details="$function_name at lib.rt:$goal_line: $condition — goal $goal_name; values: $counterexample_values"
    summary_rows+=("| $(summary_source_link "$case_name" "$goal_line") | Counterexample | $(summary_cell "$details") |")
  else
    printf 'Unsupported Rattle proof expectation %s in %s\n' "$expected" "$expected_file" >&2
    exit 1
  fi
done

printf 'RATTLE-PROOF SUMMARY proved=%s rejected-with-counterexample=%s total=%s\n' \
  "$proved" "$rejected" "${#build_files[@]}"

if [[ -n ${GITHUB_STEP_SUMMARY:-} ]]; then
  {
    printf '\n## Rattle proof results\n\n'
    printf 'Proved: **%s**; rejected with counterexamples: **%s**; total: **%s**.\n\n' \
      "$proved" "$rejected" "${#build_files[@]}"
    printf '| Case | Result | Counterexample details |\n|---|---|---|\n'
    printf '%s\n' "${summary_rows[@]}"
  } >> "$GITHUB_STEP_SUMMARY"
fi