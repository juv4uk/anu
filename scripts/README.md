# Shell scripts

[Ukrainian version](README.uk.md)

These scripts support the standalone self-hosting check and local Git commit hygiene on Linux x86-64, macOS, and Windows with Git Bash. The Rattle scripts require Linux x86-64 (native or WSL); the Anu CLI is provided by the Cargo binary, with no Bash CLI wrapper.

- `rattle.sh` builds and runs one Rattle source file without proof checking.
- `checked.sh` builds and runs a source file with the experimental checked dialect.
- `verify-rattle.sh` runs the focused memory-safety and runtime-behavior validation suite.
- `run-rattle-proofs.sh` checks expected Rattle proofs, counterexamples, and `not_checked` witness outcomes. Each `requires` function needs a direct-call `witness_<function>` that Rattle can prove; missing evidence blocks a `prove` expectation. Results go to the GitHub Actions step summary when available.
- `test-rattle-proof-summary.sh` checks proof-summary source links, Markdown escaping, missing and non-calling witnesses, and `not_checked` outcomes.
- `check-module-boundaries.sh` enforces `architecture/module-dependencies.policy` for direct imports in first-party Anu source files; `test-module-boundaries.sh` checks the policy and its fixtures.
- `bootstrap-self-hosted.sh` rebuilds seven Anu compiler generations from the checked-in Linux x86-64 seed, or an explicitly supplied seed, checks byte-for-byte equality, and runs control-flow, exact-rational, and AVX2 fallback smoke programs without Rust or Cargo. The opt-in `--refresh-repository-seed` option updates the checked-in seed from the stable generation-two output only after all generation and smoke checks pass.
- `bootstrap-self-hosted-windows.ps1` rebuilds seven Windows x86-64 compiler generations from the checked-in PE seed, checks byte-for-byte equality, and runs control-flow, exact-rational, AVX2-fill, and AVX2-array-copy smoke programs without invoking Rust or Cargo. It does not update the checked-in seed.
- `clean-commit-message.sh` removes known AI-tool co-author trailers and unmistakable promotional bylines. It preserves human co-authors, review/sign-off trailers, change IDs, and ordinary message text.
- `install-hooks.sh` enables the `.githooks/commit-msg` hook for the current clone. Run `sh scripts/install-hooks.sh` once after cloning. It does not replace a different custom `core.hooksPath`.
- `test-clean-commit-message.sh` checks that promotional lines and machine co-author trailers are removed while human attribution and unrelated metadata remain unchanged.
- `dialect-checked.patch` is the small, explicitly marked patch used by the checked-dialect bootstrap.

The Linux Rattle scripts use `rattle-toolchain.sh` to download the pinned compiler release from `juv4uk/anu-rattle`, verify its SHA-256, and extract the library from the pinned `rattle-source` checkout. They require `curl`, `git`, `sha256sum`, and `tar`.
- `opencode.ps1` hands OpenCode a fresh kit and a task and runs every program it claims something about, with the rules of `opencode-rules.md`. Windows.
