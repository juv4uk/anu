# Tests

[Ukrainian version](README.uk.md)

This directory holds Anu's language test material.

- `anu.rs` is Cargo's standard Rust integration-test entry point. It exercises the CLI and self-hosted compiler directly, including `check`, `build`, and `run` behavior.
- `rattle_comparison.rs` runs the shared corpus through the checked-in Anu seed, self-hosted generations 1–3, `rustc`, and pinned Rattle on Linux x86-64. Anu in `language/rattle-check.anu` owns expected outputs and pass/fail rules for stdout, exit status, and stderr. Configure the pinned Rattle compiler and library through `RATTLE_COMPILER` and `RATTLE_LIBRARY`; CI supplies them. Other platforms do not run the Linux ELF comparison.
- `core/` contains the supported-core examples, error cases, and deliberately forbidden-language fixtures.
- The shared comparison test prints one PASS line per fixture/reference compiler, with both exit codes, observed stdout, and stderr length. Run `cargo test -- --nocapture` to see these reports and the capability matrix; CI uses this option too.
- `cargo test` checks every top-level `core/*.anu` and `core/errors/*.anu` fixture against explicit acceptance expectations in `anu.rs`, including known limits of partial type checking. Every fixture in `core/forbidden/` must be rejected with a source-line diagnostic. Update the expectations when adding a fixture or expanding compiler support; this matrix records current compiler behavior, not a proof of all language behavior.
- Print the fixture-by-fixture compiler capability matrix with `cargo test --test anu capability_matrix -- --nocapture --test-threads=1`. It lists accepted and rejected examples and per-group totals for the supported core, partial type checker, and forbidden language forms. The report names the Anu self-hosted compiler on Linux x86-64 and the Rust fallback on other targets.
- `rattle/` contains source programs compiled by every Anu generation, `rustc`, and Rattle, including recursion, short-circuit boolean operators with observable right-side effects, nested loops and arrays, arrays of structs, signed division/remainder, and literal power-of-two division, remainder, and multiplication across 8-, 16-, 32-, and 64-bit values. The Rattle test adds its required Rust dialect declaration to the same source text. This catches code-generation regressions against two independent compilers as well as differences between self-hosted generations.
- `benches/compiler_comparison.rs` is a standalone Linux x86-64 benchmark, not part of `cargo test`. It measures compile latency, executable process runtime, and output size for shared workloads; see [compiler benchmarks](../docs/COMPILER-BENCHMARKS.md).
- `semantics/` contains executable cases for the language behavior documented in the [language reference](../docs/reference/language.md).
- `verification/` contains proof-oriented examples and inputs for Rattle. These are proof cases, not Rust crates, and they do not prove the Anu compiler itself.

Run the compiler integration tests from the repository root with `cargo test`. On Linux x86-64 the shared corpus runs through the seed, all three self-hosted generations, `rustc`, and Rattle. Configure `RATTLE_COMPILER` and `RATTLE_LIBRARY` to point to the pinned Rattle compiler and library before running. The CI Linux job supplies these pinned dependencies and runs the full test suite.
The proof corpus is retained as historical research material; its former Python
translator and CI workflow have been removed.
