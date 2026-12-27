#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
BAZEL=${BAZEL:-bazel}
VERIFICATION_ROOT=${RATTLE_VERIFICATION_ROOT:-"$ROOT/tests/verification"}
cd "$VERIFICATION_ROOT"

shopt -s globstar nullglob
build_files=(*/BUILD.bazel)
if ((${#build_files[@]} == 0)); then
  printf 'No executable Rattle proof packages found\n' >&2
  exit 1
fi

proved=0
rejected=0
not_checked=0
summary_rows=()
required_functions=()
declare -A declared_functions=()
declare -A witness_calls=()
source_uncertain=''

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

inspect_requirement_witnesses() {
  local case_name=$1
  local source_file line trimmed current_function='' body_function=''
  local in_signature=0 current_has_requires=0
  local body_statement_count=0 body_call='' body_invalid=0
  local call_expression='^(return[[:space:]]+)?([A-Za-z_][A-Za-z0-9_]*)[[:space:]]*\(.*\);?$'
  local -a source_files=("$case_name"/src/**/*.rt)

  required_functions=()
  declared_functions=()
  witness_calls=()
  source_uncertain=''
  if ((${#source_files[@]} == 0)); then
    source_uncertain='missing-source'
    return
  fi

  for source_file in "${source_files[@]}"; do
    while IFS= read -r line || [[ -n $line ]]; do
      line=${line%%//*}
      trimmed=${line#"${line%%[![:space:]]*}"}
      trimmed=${trimmed%"${trimmed##*[![:space:]]}"}

      if [[ -n $body_function ]]; then
        if [[ $trimmed == '}' ]]; then
          if ((body_statement_count == 1 && body_invalid == 0)) && [[ -n $body_call ]]; then
            witness_calls["$body_function:$body_call"]=1
          fi
          body_function=''
        elif [[ -n $trimmed ]]; then
          if ((body_statement_count == 0)) && [[ $trimmed =~ $call_expression ]]; then
            body_call=${BASH_REMATCH[2]}
          else
            body_invalid=1
          fi
          ((body_statement_count += 1))
        fi
        continue
      fi

      if [[ $line =~ ^[[:space:]]*(pub[[:space:]]+)?fn[[:space:]]+([A-Za-z_][A-Za-z0-9_]*) ]]; then
        if ((in_signature)); then
          if ((current_has_requires)); then
            required_functions+=("$current_function")
          fi
          source_uncertain='unrecognized-function-signature'
        fi
        current_function=${BASH_REMATCH[2]}
        declared_functions["$current_function"]=1
        in_signature=1
        current_has_requires=0
        if [[ $line =~ (^|[^[:alnum:]_])requires([^[:alnum:]_]|$) ]]; then
          current_has_requires=1
        fi
        if [[ $line == *'{'* && $line != *requires* && $line != *ensures* ]]; then
          if ((current_has_requires)); then
            required_functions+=("$current_function")
          fi
          if [[ $current_function == witness_* ]]; then
            body_function=$current_function
            body_statement_count=0
            body_call=''
            body_invalid=0
          fi
          in_signature=0
          current_function=''
        fi
        continue
      fi

      if [[ $line =~ (^|[^[:alnum:]_])requires([^[:alnum:]_]|$) ]]; then
        if ((in_signature)); then
          current_has_requires=1
        else
          source_uncertain='unmapped-requires-clause'
        fi
      fi
      if ((in_signature)) && [[ $line =~ ^[[:space:]]*\{[[:space:]]*$ ]]; then
        if ((current_has_requires)); then
          required_functions+=("$current_function")
        fi
        if [[ $current_function == witness_* ]]; then
          body_function=$current_function
          body_statement_count=0
          body_call=''
          body_invalid=0
        fi
        in_signature=0
        current_function=''
      fi
    done < "$source_file"
  done

  if ((in_signature)); then
    if ((current_has_requires)); then
      required_functions+=("$current_function")
    fi
    source_uncertain='unterminated-function-signature'
  fi
  if [[ -n $body_function ]]; then
    source_uncertain='unterminated-witness-body'
  fi
}

for build_file in "${build_files[@]}"; do
  case_name=${build_file%/BUILD.bazel}
  expected_file=$case_name/expected
  if [[ ! -f $expected_file ]]; then
    printf 'Missing expected result for Rattle proof package: %s\n' "$case_name" >&2
    exit 1
  fi
  expected=$(<"$expected_file")
  if [[ $expected != prove && $expected != reject && $expected != not_checked ]]; then
    printf 'Unsupported Rattle proof expectation %s in %s\n' "$expected" "$expected_file" >&2
    exit 1
  fi

  inspect_requirement_witnesses "$case_name"
  missing_witnesses=()
  for required_function in "${required_functions[@]}"; do
    witness_function="witness_$required_function"
    if [[ -z ${declared_functions[$witness_function]+present} ]] || \
      [[ -z ${witness_calls[$witness_function:$required_function]+present} ]]; then
      missing_witnesses+=("$required_function")
    fi
  done

  coverage_reason=''
  if [[ -n $source_uncertain ]]; then
    coverage_reason="unsupported-requirement-source:$source_uncertain"
  elif ((${#missing_witnesses[@]} > 0)); then
    coverage_reason="missing-or-unsupported-witness:${missing_witnesses[*]}"
  fi

  if [[ $expected == not_checked && -n $coverage_reason ]]; then
    ((not_checked += 1))
    printf 'RATTLE-WITNESS NOT CHECKED case=%s reason=%s\n' "$case_name" "$coverage_reason"
    summary_rows+=("| $(summary_source_link "$case_name") | Not checked | $(summary_cell "$coverage_reason") |")
    continue
  elif [[ -n $coverage_reason ]]; then
    printf 'Rattle proof lacks requirement witness evidence: case=%s reason=%s\n' "$case_name" "$coverage_reason" >&2
    exit 1
  fi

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
    printf 'RATTLE-PROOF PASS case=%s expected=prove observed=proved witnesses=%s\n' \
      "$case_name" "${#required_functions[@]}"
    summary_rows+=("| $(summary_source_link "$case_name") | Proved | requirement witnesses: ${#required_functions[@]} |")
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
  elif [[ $expected == not_checked ]]; then
    if ((status == 0)); then
      printf 'Rattle proved a case whose requirement witness should be unavailable: %s\n' "$case_name" >&2
      exit 1
    fi
    function_name=$(printf '%s\n' "$log" | sed -n 's/^error: `\([^`]*\)` has goals.*/\1/p' | head -n 1)
    goal_record=$(printf '%s\n' "$log" | sed -n 's/.*goal \([^,]*\), line \([0-9][0-9]*\) :.*/\1|\2/p' | head -n 1)
    witness_found=0
    for required_function in "${required_functions[@]}"; do
      if [[ $function_name == "witness_$required_function" ]]; then
        witness_found=1
        break
      fi
    done
    if ((witness_found == 0)) || [[ -z $goal_record ]] || \
      [[ $log != *"has goals that its tactic doesn't prove"* ]]; then
      printf '%s\n' "$log" >&2
      printf 'Rattle failure is not an unproved requirement witness: %s\n' "$case_name" >&2
      exit 1
    fi
    goal_name=${goal_record%|*}
    goal_line=${goal_record#*|}
    ((not_checked += 1))
    details="$function_name could not establish the requirements; goal $goal_name"
    printf 'RATTLE-WITNESS NOT CHECKED case=%s function=%s goal=%s reason=rattle-could-not-prove-witness\n' \
      "$case_name" "$function_name" "$goal_name"
    summary_rows+=("| $(summary_source_link "$case_name" "$goal_line") | Not checked | $(summary_cell "$details") |")
  else
    printf 'Internal error: unhandled Rattle proof expectation %s in %s\n' "$expected" "$expected_file" >&2
    exit 1
  fi
done

printf 'RATTLE-PROOF SUMMARY proved=%s rejected-with-counterexample=%s not-checked=%s total=%s\n' \
  "$proved" "$rejected" "$not_checked" "${#build_files[@]}"

if [[ -n ${GITHUB_STEP_SUMMARY:-} ]]; then
  {
    printf '\n## Rattle proof results\n\n'
    printf 'Proved: **%s**; rejected with counterexamples: **%s**; not checked: **%s**; total: **%s**.\n\n' \
      "$proved" "$rejected" "$not_checked" "${#build_files[@]}"
    printf '| Case | Result | Details |\n|---|---|---|\n'
    printf '%s\n' "${summary_rows[@]}"
  } >> "$GITHUB_STEP_SUMMARY"
fi