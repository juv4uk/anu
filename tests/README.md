# Tests

[Ukrainian version](README.uk.md)

This directory holds Anu's language test material.

- `anu.rs` is Cargo's standard Rust integration-test entry point. It exercises the Rust CLI and self-hosted compiler directly.
- `rattle_comparison.rs` uses Rust to launch Anu and the pinned Rattle compiler, then passes their process results to the Anu checker in `language/rattle-check.anu`. Anu owns the expected outputs and pass/fail rules. A regular Linux test also checks the Anu matcher's accept/reject contract using synthetic results, without Rattle. The dedicated Ubuntu CI job supplies the compiler and library; run it with `cargo test --test rattle_comparison -- --ignored` after setting `RATTLE_COMPILER` and `RATTLE_LIBRARY`.
- `core/` contains the supported-core examples, error cases, and deliberately forbidden-language fixtures.
- `rattle/` contains source programs shared by Anu and the Rattle comparison test, including signed division and remainder. The test adds Rattle's required Rust dialect declaration to the same source text.
- `semantics/` contains executable cases for the language behavior documented in the [language reference](../docs/reference/language.md).
- `verification/` contains proof-oriented examples and inputs for Rattle. These are proof cases, not Rust crates, and they do not prove the Anu compiler itself.

Run the compiler integration tests from the repository root with `cargo test`. The Anu checker contract test runs on Linux using synthetic results; the real Rattle comparison is ignored by default because it needs a separate Linux x86-64 toolchain. CI runs the comparison explicitly with pinned dependencies.
The proof corpus is retained as historical research material; its former Python
translator and CI workflow have been removed.
