# Shell scripts

[Ukrainian version](README.uk.md)

These scripts support optional Rattle experiments and local Git commit hygiene on Linux x86-64, macOS, and Windows with Git Bash.

The Anu CLI script is currently supported on Linux x86-64:

- `anu.sh` builds the compiler from the checked-in seed on first use, then runs `help`, `check`, `build`, or `run` without Rust or Cargo. It uses Bash and standard Linux utilities as its system adapter.
- `test-rust-free-cli.sh` verifies the CLI with `cargo` and `rustc` removed from `PATH`.

- `rattle.sh` builds and runs one Rattle source file without proof checking.
- `checked.sh` builds and runs a source file with the experimental checked dialect.
- `verify-rattle.sh` runs the focused memory-safety and runtime-behavior validation suite.
- `bootstrap-self-hosted.sh` rebuilds and compares two Anu compiler generations from the checked-in Linux x86-64 seed, without invoking Rust or Cargo.
- `clean-commit-message.sh` removes known AI-tool co-author trailers and unmistakable promotional bylines. It preserves human co-authors, review/sign-off trailers, change IDs, and ordinary message text.
- `install-hooks.sh` enables the `.githooks/commit-msg` hook for the current clone. Run `sh scripts/install-hooks.sh` once after cloning. It does not replace a different custom `core.hooksPath`.
- `test-clean-commit-message.sh` checks that promotional lines and machine co-author trailers are removed while human attribution and unrelated metadata remain unchanged.
- `dialect-checked.patch` is the small, explicitly marked patch used by the checked-dialect bootstrap.

The scripts expect the Rattle fork and the compiler artifact in the sibling repository layout documented in [the validation notes](../research/RATTLE-VALIDATION.md).
