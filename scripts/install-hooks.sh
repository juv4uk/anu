#!/bin/sh
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
set -eu

fail() {
    printf '%s\n' "CML Git hooks: $1" >&2
    exit 1
}

repo_root=$(git rev-parse --show-toplevel 2>/dev/null) || fail "run this script inside a Git working tree"
hooks_dir="$repo_root/githooks"
cleaner="$repo_root/scripts/clean-commit-message.sh"

[ -f "$hooks_dir/commit-msg" ] || fail "commit-msg hook is missing"
[ -f "$cleaner" ] || fail "commit-message cleaner is missing"

chmod +x "$hooks_dir/commit-msg" "$cleaner"
git -C "$repo_root" config --local core.hooksPath githooks
configured=$(git -C "$repo_root" config --local --get core.hooksPath || true)
[ "$configured" = "githooks" ] || fail "could not enable githooks"

sh "$repo_root/scripts/test-clean-commit-message.sh"

printf '%s\n' "CML Git hooks enabled for $repo_root"