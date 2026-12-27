# Tests

[Ukrainian version](README.uk.md)

This directory holds Anu's language test material.

- `../scripts/test-rust-free-cli.sh` runs the self-hosted CLI smoke test with `cargo` and `rustc` absent from `PATH`; it checks exact rational output through `check`, `build`, and `run`.
- `anu.rs` is Cargo's standard Rust integration-test entry point. It exercises the Rust CLI and self-hosted compiler directly.
- `rattle_comparison.rs` uses Rust to launch Anu, `rustc`, and the pinned Rattle compiler, then passes their process results to the Anu checker in `language/rattle-check.anu`. Anu owns the expected outputs and pass/fail rules. On Linux x86-64, `cargo test` runs both the `rustc` and Rattle comparisons; the Rattle compiler and library must be configured through `RATTLE_COMPILER` and `RATTLE_LIBRARY`. CI supplies the pinned toolchain. Windows runs the `rustc` comparison but not the Linux-only Rattle comparison.
- `core/` contains the supported-core examples, error cases, and deliberately forbidden-language fixtures.
- `cargo test` checks every top-level `core/*.anu` and `core/errors/*.anu` fixture against explicit acceptance expectations in `anu.rs`, including known limits of partial type checking. Every fixture in `core/forbidden/` must be rejected with a source-line diagnostic. Update the expectations when adding a fixture or expanding compiler support; this matrix records current compiler behavior, not a proof of all language behavior.
- Print the fixture-by-fixture compiler capability matrix with `cargo test --test anu capability_matrix -- --nocapture --test-threads=1`. It lists accepted and rejected examples and per-group totals for the supported core, partial type checker, and forbidden language forms. The report names the Anu self-hosted compiler on Linux x86-64 and the Rust fallback on other targets.
- `rattle/` contains source programs shared by Anu, `rustc`, and the Rattle comparison tests, including signed division and remainder. The Rattle test adds its required Rust dialect declaration to the same source text.
- `benches/compiler_comparison.rs` is a standalone Linux x86-64 benchmark, not part of `cargo test`. It measures compile latency, executable process runtime, and output size for shared workloads; see [compiler benchmarks](../docs/COMPILER-BENCHMARKS.md).
- `semantics/` contains executable cases for the language behavior documented in the [language reference](../docs/reference/language.md).
- `verification/` contains proof-oriented examples and inputs for Rattle. These are proof cases, not Rust crates, and they do not prove the Anu compiler itself.

Run the compiler integration tests from the repository root with `cargo test`. On Linux x86-64 this includes comparisons with both `rustc` and Rattle; configure `RATTLE_COMPILER` and `RATTLE_LIBRARY` to point to the pinned Rattle compiler and library before running. The CI Linux job supplies these pinned dependencies and runs the full test suite.
The proof corpus is retained as historical research material; its former Python
translator and CI workflow have been removed.
