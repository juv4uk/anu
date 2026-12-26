#!/bin/sh
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
set -eu

repo_root=$(git rev-parse --show-toplevel)
cleaner="$repo_root/scripts/clean-commit-message.sh"
hook="$repo_root/.githooks/commit-msg"
[ -f "$hook" ] || { printf '%s\n' 'commit-msg hook is missing' >&2; exit 1; }

tmp_dir=$(mktemp -d "${TMPDIR:-/tmp}/anu-message-test.XXXXXX")
message_file="$tmp_dir/message"
expected_file="$tmp_dir/expected"
cleanup() {
    rm -f "$message_file" "$expected_file"
    rmdir "$tmp_dir"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

cat > "$message_file" <<'MESSAGE'
subject

Ordinary explanation stays.
Our project supports OpenAI-compatible APIs.
Reviewed-by: Ada Example <ada@example.org>
Signed-off-by: Owner <owner@example.org>
Change-Id: I1234567890
Co-authored-by: Junie <junie@jetbrains.com>
Co-authored-by: Claude Sonnet <noreply@anthropic.com>
Co-authored-by: Manus <agent@manus.im>
Co-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>
Co-authored-by: sens-remint-bot <sens-remint-bot@users.noreply.github.com>
Co-authored-by: opencode-sens <opencode@local>
Co-authored-by: Ada Example <ada@example.org>
Generated with Claude Code
Powered by OpenAI Codex
Created with Junie
juv4uk commented on this with [ChatGPT Codex Connector]
MESSAGE

cat > "$expected_file" <<'EXPECTED'
subject

Ordinary explanation stays.
Our project supports OpenAI-compatible APIs.
Reviewed-by: Ada Example <ada@example.org>
Signed-off-by: Owner <owner@example.org>
Change-Id: I1234567890
Co-authored-by: Ada Example <ada@example.org>
EXPECTED

sh "$cleaner" "$message_file"
cmp "$expected_file" "$message_file"

# The commit-msg hook must apply the same cleanup automatically.
cat >> "$message_file" <<'MESSAGE'
Co-authored-by: Junie <junie@jetbrains.com>
Generated with Claude Code
MESSAGE
sh "$hook" "$message_file"
cmp "$expected_file" "$message_file"

# Cleanup is idempotent and leaves ordinary commit metadata unchanged.
cp "$message_file" "$expected_file"
sh "$cleaner" "$message_file"
cmp "$expected_file" "$message_file"

printf '%s\n' 'Commit-message cleaner tests passed.'
