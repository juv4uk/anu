#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
POLICY=${1:-"$ROOT/architecture/module-dependencies.policy"}
if (($# > 0)); then
  shift
fi
if (($# > 0)); then
  source_roots=("$@")
else
  source_roots=("$ROOT/language" "$ROOT/lib")
fi

if [[ ! -f $POLICY ]]; then
  printf 'Module dependency policy not found: %s\n' "$POLICY" >&2
  exit 2
fi

declare -A rules=()
policy_count=0
while IFS= read -r line || [[ -n $line ]]; do
  line=${line%%#*}
  [[ $line =~ ^[[:space:]]*$ ]] && continue
  read -r action source_module target_module extra <<< "$line"
  if [[ -n ${extra:-} || ! $source_module =~ ^[A-Za-z_][A-Za-z0-9_]*(::[A-Za-z_][A-Za-z0-9_]*)*$ || ! $target_module =~ ^[A-Za-z_][A-Za-z0-9_]*$ ]]; then
    printf 'Invalid module dependency policy row: %s\n' "$line" >&2
    exit 2
  fi
  if [[ $action != allow && $action != deny ]]; then
    printf 'Invalid module dependency policy action: %s\n' "$action" >&2
    exit 2
  fi
  rule_key="$source_module->$target_module"
  if [[ -n ${rules[$rule_key]+present} ]]; then
    printf 'Duplicate module dependency policy row: %s\n' "$line" >&2
    exit 2
  fi
  rules[$rule_key]=$action
  policy_count=$((policy_count + 1))
done < "$POLICY"

if ((policy_count == 0)); then
  printf 'Module dependency policy is empty: %s\n' "$POLICY" >&2
  exit 2
fi

dependencies=0
violations=0
for source_root in "${source_roots[@]}"; do
  if [[ ! -d $source_root ]]; then
    printf 'Module source directory not found: %s\n' "$source_root" >&2
    exit 2
  fi
  source_root=$(cd "$source_root" && pwd)
  while IFS= read -r -d '' source_file; do
    if grep -Fq '#![dialect(Rust)]' "$source_file"; then
      continue
    fi

    relative_path=${source_file#"$source_root"/}
    relative_module=${relative_path%.anu}
    source_module=${relative_module//\//::}
    display_path=${source_file#"$ROOT"/}
    line_number=0
    while IFS= read -r line || [[ -n $line ]]; do
      line_number=$((line_number + 1))
      line=${line%%//*}
      trimmed=${line#"${line%%[![:space:]]*}"}
      if [[ $trimmed =~ ^(pub[[:space:]]+)?use[[:space:]]+(crate::)?([A-Za-z_][A-Za-z0-9_]*)::.*\;[[:space:]]*$ ]]; then
        target_module=${BASH_REMATCH[3]}
      elif [[ $trimmed =~ ^(pub[[:space:]]+)?mod[[:space:]]+([A-Za-z_][A-Za-z0-9_]*)[[:space:]]*\;[[:space:]]*$ ]]; then
        target_module=${BASH_REMATCH[2]}
      else
        continue
      fi

      dependencies=$((dependencies + 1))
      rule_key="$source_module->$target_module"
      case ${rules[$rule_key]-} in
        allow)
          printf 'MODULE-BOUNDARY ALLOW source=%s target=%s at=%s:%s\n' \
            "$source_module" "$target_module" "$display_path" "$line_number"
          ;;
        deny)
          printf '%s:%s: forbidden module dependency: %s -> %s\n' \
            "$display_path" "$line_number" "$source_module" "$target_module" >&2
          violations=$((violations + 1))
          ;;
        *)
          printf '%s:%s: unclassified module dependency: %s -> %s\n' \
            "$display_path" "$line_number" "$source_module" "$target_module" >&2
          violations=$((violations + 1))
          ;;
      esac
    done < "$source_file"
  done < <(find "$source_root" -type f -name '*.anu' -print0)
done

if ((violations > 0)); then
  printf 'MODULE-BOUNDARIES FAIL dependencies=%s violations=%s\n' "$dependencies" "$violations" >&2
  exit 1
fi

printf 'MODULE-BOUNDARIES PASS dependencies=%s\n' "$dependencies"