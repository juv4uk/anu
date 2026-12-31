#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
# Gives every tests/verification/*/core.anu to Rattle and compares the verdict with `expected`.
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
BAZEL=${BAZEL:-bazel}
CASES=$ROOT/tests/verification
cd "$CASES"

rm -rf anu_generated
proved=0
rejected=0
not_judged=0
wrong=0

for source in */core.anu; do
  name=${source%/core.anu}
  package=anu_generated/$name
  mkdir -p "$package/proofs" "$package/src"
  printf 'load("@rattle//bazel:rules.bzl", "rattle_library")\n\nrattle_library(name = "%s")\n' \
    "$name" > "$package/BUILD.bazel"
  printf 'mod proofs {𝓁} where\npub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic\n' \
    > "$package/proofs/Lib.antt"
  tr -d '\r' < "$source" | awk -f "$ROOT/scripts/anu-to-rattle.awk" > "$package/src/lib.rt"

  # Rattle proves only total functions: one left without the mark would be accepted unread.
  functions=$(grep -E '^(pub )?fn ' "$package/src/lib.rt" | grep -cvE '^(pub )?fn main[ (]' || true)
  total=$(grep -c '^#\[total\]$' "$package/src/lib.rt" || true)
  if ((functions == 0 || functions != total)); then
    printf 'ANU-PROOF FAIL case=%s only %s of %s functions would be proved\n' "$name" "$total" "$functions"
    wrong=$((wrong + 1))
    continue
  fi

  if log=$("$BAZEL" build "//$package:$name" --lockfile_mode=error --noshow_progress 2>&1); then
    verdict=prove
  elif [[ $log == *"has goals that its tactic doesn't prove"* && $log == *"goal fails"* ]]; then
    verdict=reject
  else
    verdict=refused
  fi

  expected=$(tr -d '\r' < "$name/expected")
  listed=$(awk -v name="$name" '$1 == name { print $2 }' anu-not-judged)
  case $listed in
    vacuous) wanted=prove ;;
    refused) wanted=refused ;;
    *) wanted=$expected ;;
  esac

  if [[ $verdict != "$wanted" ]]; then
    printf '%s\n' "$log"
    printf 'ANU-PROOF FAIL case=%s wanted=%s got=%s\n' "$name" "$wanted" "$verdict"
    wrong=$((wrong + 1))
  elif [[ -n $listed ]]; then
    not_judged=$((not_judged + 1))
    printf 'ANU-PROOF NOT-JUDGED case=%s kind=%s\n' "$name" "$listed"
  elif [[ $verdict == prove ]]; then
    proved=$((proved + 1))
    printf 'ANU-PROOF PASS case=%s proved\n' "$name"
  else
    rejected=$((rejected + 1))
    printf 'ANU-PROOF PASS case=%s rejected\n' "$name"
  fi
done

summary="proved=$proved rejected=$rejected not-judged=$not_judged wrong=$wrong"
printf 'ANU-PROOF SUMMARY %s\n' "$summary"
if [[ -n ${GITHUB_STEP_SUMMARY:-} ]]; then
  printf '\n## Anu programs judged by Rattle\n\n%s\n' "$summary" >> "$GITHUB_STEP_SUMMARY"
fi
((wrong == 0))
