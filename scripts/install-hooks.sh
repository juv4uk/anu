#!/bin/sh
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
set -eu

fail() {
    printf '%s\n' "Anu Git hooks: $1" >&2
    exit 1
}

repo_root=$(git rev-parse --show-toplevel 2>/dev/null) || fail "run this script inside an Anu Git working tree"
hooks_dir="$repo_root/.githooks"
hook="$hooks_dir/commit-msg"
cleaner="$repo_root/scripts/clean-commit-message.sh"
tester="$repo_root/scripts/test-clean-commit-message.sh"

[ -f "$hook" ] || fail "commit-msg hook is missing"
[ -f "$cleaner" ] || fail "commit-message cleaner is missing"
[ -f "$tester" ] || fail "commit-message cleaner test is missing"

configured=$(git -C "$repo_root" config --local --get core.hooksPath || true)
if [ -n "$configured" ] && [ "$configured" != ".githooks" ]; then
    fail "core.hooksPath is already set to '$configured'; refusing to replace a custom hook path"
fi

chmod +x "$hook" "$cleaner" "$tester"
git -C "$repo_root" config --local core.hooksPath .githooks
[ "$(git -C "$repo_root" config --local --get core.hooksPath)" = ".githooks" ] || fail "could not enable .githooks"

sh "$tester"
printf '%s\n' "Anu commit-message cleanup enabled for $repo_root"
