# Tests

[Ukrainian version](README.uk.md)

This directory holds Anu's language test material.

Windows x86-64 is the primary local development platform. Run the ordinary test suite
from PowerShell with `cargo test --locked`; this exercises native PE generation and
execution without WSL. Linux-only self-hosting and Rattle checks remain in Linux CI;
see the [Windows development guide](../docs/WINDOWS-DEVELOPMENT.md).

The CLI accepts `-` instead of a source path for `check`, `build`, and `run`, reading
the source from stdin. `run -` consumes stdin as source, so the generated program sees
end-of-file on stdin. Integration tests cover `check -` and `build -` on all hosts and
`run -` on Linux.

- `anu.rs` is Cargo's standard Rust integration-test entry point. It exercises the CLI and self-hosted compiler directly, including `check`, `build`, and `run` behavior. On Linux x86-64, it runs recursion under a 256 KiB stack limit and under `ANU_RUN_STACK_LIMIT_BYTES=65536`, checking failure without requiring a particular OS signal or diagnostic; a simple program must succeed with an 8 MiB configured stack. Memory-limit regressions verify that a small rational program succeeds with `ANU_RUN_MEMORY_LIMIT_BYTES=16777216`, that 200,000 exact additions of `0.1` produce `200001/10` under a 256 KiB runtime data limit, and that a 1-byte limit denies heap growth with exit status 101; they also verify that `ANU_COMPILE_MEMORY_LIMIT_BYTES=268435456` permits compilation and that zero or 1 byte is rejected. Timeout regressions verify that `ANU_COMPILE_TIMEOUT_MS` allows a quick compile and stops the self-hosted compiler, while `ANU_RUN_TIMEOUT_MS` allows a quick program and stops an infinite loop with status 124; both require stable diagnostics and use an outer watchdog.
- On Windows x86-64, `anu.rs` verifies that `build` emits PE32+, that a generated program runs natively and prints exact rational results, and that `anu run` executes that PE directly instead of routing it through WSL. It checks `system::argument_count` with and without arguments and `system::argument_byte` for ASCII, spaces, multibyte UTF-8, end offsets, out-of-range indexes, and no arguments. The Windows backend uses Win32 console, heap, command-line parsing, and UTF-16-to-UTF-8 conversion APIs.
- `rattle_comparison.rs` runs 17 programs through the checked-in Anu seed, self-hosted generations 1–6, `rustc`, and pinned Rattle on Linux x86-64. The shared corpus includes an `i32` array-fill case; the generation-6 tests also check AVX2 instruction generation and scalar-fallback behavior. It checks generated arithmetic and evaluator programs, then runs `generators/grammar_mutation.anu`: twelve valid templates and twelve one-token mutations. The harness checks generator reproducibility, acceptance or rejection, and the reported source line across the seed and generations 1–6; it also runs `core/09-checker.anu` on all 24 cases and compares its classification and rejection line. `rustc` and Rattle confirm acceptance or rejection for the shared Rust-like subset. This is a bounded template corpus and a core-grammar checker, not unrestricted fuzzing or a full-language oracle. Configure the pinned Rattle compiler and library through `RATTLE_COMPILER` and `RATTLE_LIBRARY`; CI supplies them. Other platforms do not run the Linux ELF comparison.
- `core/` contains the supported-core examples, error cases, deliberately forbidden-language fixtures, and `09-checker.anu`, an Anu-written checker for the documented core grammar.
- The shared comparison test prints one PASS line per fixture/reference compiler, with both exit codes, observed stdout, and stderr length. Run `cargo test -- --nocapture` to see these reports and the capability matrix; CI uses this option too.
- `cargo test` checks every top-level `core/*.anu` and `core/errors/*.anu` fixture against explicit acceptance expectations in `anu.rs`, including known limits of partial type checking. Every fixture in `core/forbidden/` must be rejected with a source-line diagnostic. Update the expectations when adding a fixture or expanding compiler support; this matrix records current compiler behavior, not a proof of all language behavior.
- Print the fixture-by-fixture compiler capability matrix with `cargo test --test anu capability_matrix -- --nocapture --test-threads=1`. It lists accepted and rejected examples and per-group totals for the supported core, partial type checker, and forbidden language forms. The report distinguishes the Windows PE backend from the Linux x86-64 self-hosted compiler; other host platforms are not claimed as supported.
- `rattle/` contains source programs compiled by every Anu generation, `rustc`, and Rattle, including recursion, short-circuit boolean operators with observable right-side effects, nested loops and arrays, arrays of structs, signed division/remainder, and literal power-of-two division, remainder, and multiplication across 8-, 16-, 32-, and 64-bit values. The generated arithmetic program adds fixed-seed unsigned addition, subtraction, multiplication, division, and remainder cases and computes their expected output in Anu. The Rattle test adds its required Rust dialect declaration to the same source text. This catches code-generation regressions against two independent compilers as well as differences between self-hosted generations.
- `benches/compiler_comparison.rs` is a standalone Linux x86-64 benchmark, not part of `cargo test`. It measures compile latency, executable process runtime, and output size for shared workloads; see [compiler benchmarks](../docs/COMPILER-BENCHMARKS.md).
- `semantics/` contains executable cases for the language behavior documented in the [language reference](../docs/reference/language.md).
- `architecture/` contains allowed, forbidden, and unclassified module dependency fixtures for the repository-side checker described in [module dependency contracts](../docs/ARCHITECTURE-CONTRACTS.md). Run `bash scripts/test-module-boundaries.sh`; the checker recognizes only the documented import/declaration forms and does not guarantee compiler behavior.
- `verification/` contains Rattle proof cases. Linux CI checks each `BUILD.bazel` target against `prove`, `reject`, or `not_checked`. Every function with `requires` needs a `witness_<function>` whose body is one direct call with concrete arguments; Rattle must prove that call before the case can be counted as proved. Missing or unsupported evidence blocks a `prove` expectation; cases explicitly expected as `not_checked` report that status, and a missing-witness case is classified before invoking Bazel. An unproved witness can never count as a proof. Rejected cases print a `RATTLE-COUNTEREXAMPLE` line and appear with source links, function, condition, proof goal, and values in the GitHub Actions step summary; unavailable values are labeled. `scripts/test-rattle-proof-summary.sh` checks summary formatting, missing witnesses, and non-calling witness functions. A witness demonstrates one concrete call satisfying all of a function's requirements; it does not prove the compiler or all program behavior. Historical cases without a Bazel target are not automated.

Run the compiler integration tests from the repository root with `cargo test`. On Linux x86-64 the shared corpus runs through the seed, all six self-hosted generations, `rustc`, and Rattle. For a fresh local setup, run:

```bash
git clone https://github.com/juv4uk/anu-rattle.git rattle-source
git -C rattle-source checkout c735baaf8030a3118e87fad207e5935c9be24013
source scripts/rattle-toolchain.sh
anu_rattle_toolchain "$PWD"
cargo test --locked --test rattle_comparison
```

The helper downloads the pinned compiler release from `juv4uk/anu-rattle`, verifies its SHA-256, and extracts the library from the pinned source commit. The CI Linux job uses the same source revision, release tag, and checksum. This is behavioral comparison; the Rattle compiler command does not prove the fixtures.
