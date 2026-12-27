# Tests

[Ukrainian version](README.uk.md)

This directory holds Anu's language test material.

- `anu.rs` is Cargo's standard Rust integration-test entry point. It exercises the Rust CLI and self-hosted compiler directly.
- `rattle_comparison.rs` uses Rust to launch Anu, `rustc`, and the pinned Rattle compiler, then passes their process results to the Anu checker in `language/rattle-check.anu`. Anu owns the expected outputs and pass/fail rules. The Linux `rustc` comparison runs as part of `cargo test`; the Rattle comparison remains ignored by default and uses the pinned compiler and library in its Ubuntu CI job. To run it locally, set `RATTLE_COMPILER` and `RATTLE_LIBRARY`, then run `cargo test --test rattle_comparison -- --ignored`.
- `core/` contains the supported-core examples, error cases, and deliberately forbidden-language fixtures.
- `cargo test` checks every top-level `core/*.anu` and `core/errors/*.anu` fixture against explicit acceptance expectations in `anu.rs`, including known limits of partial type checking. Every fixture in `core/forbidden/` must be rejected with a source-line diagnostic. Update the expectations when adding a fixture or expanding compiler support; this matrix records current compiler behavior, not a proof of all language behavior.
- `rattle/` contains source programs shared by Anu, `rustc`, and the Rattle comparison tests, including signed division and remainder. The Rattle test adds its required Rust dialect declaration to the same source text.
- `semantics/` contains executable cases for the language behavior documented in the [language reference](../docs/reference/language.md).
- `verification/` contains proof-oriented examples and inputs for Rattle. These are proof cases, not Rust crates, and they do not prove the Anu compiler itself.

Run the compiler integration tests from the repository root with `cargo test`. On Linux this includes comparison of the shared programs with `rustc`. The real Rattle comparison is ignored by default because it needs a separate Linux x86-64 toolchain; CI runs it explicitly with pinned dependencies.
The proof corpus is retained as historical research material; its former Python
translator and CI workflow have been removed.
