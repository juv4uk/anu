# Tests

[Ukrainian version](README.uk.md)

This directory holds Anu's language test material.

Windows x86-64 is the primary development and required CI platform. Run the ordinary
test suite from PowerShell with `cargo test --locked`; this exercises native PE
generation and execution, and compares shared fixtures with `rustc` and Rattle-Wins-11.
The main Anu test workflow has no Linux-only test job. Linux ELF release and seed
maintenance remain platform-specific build tasks; see the
[Windows development guide](../docs/WINDOWS-DEVELOPMENT.md).

The CLI accepts `-` instead of a source path for `check`, `build`, and `run`, reading
the source from stdin. `run -` consumes stdin as source, so the generated program sees
end-of-file on stdin. Integration tests cover `check -` and `build -` on all hosts and
`run -` on Linux.

- `anu.rs` is Cargo's standard Rust integration-test entry point. It exercises the CLI and self-hosted compiler directly, including `check`, `build`, and `run` behavior. On Linux x86-64, it runs recursion under a 256 KiB stack limit and under `ANU_RUN_STACK_LIMIT_BYTES=65536`, checking failure without requiring a particular OS signal or diagnostic; a simple program must succeed with an 8 MiB configured stack. Memory-limit regressions verify that a small rational program succeeds with `ANU_RUN_MEMORY_LIMIT_BYTES=16777216`, that 200,000 exact additions of `0.1` produce `200001/10` under a 256 KiB runtime data limit, and that a 1-byte limit denies heap growth with exit status 101; they also verify that `ANU_COMPILE_MEMORY_LIMIT_BYTES=268435456` permits compilation and that zero or 1 byte is rejected. Timeout regressions verify that `ANU_COMPILE_TIMEOUT_MS` allows a quick compile and stops the self-hosted compiler, while `ANU_RUN_TIMEOUT_MS` allows a quick program and stops an infinite loop with status 124; both require stable diagnostics and use an outer watchdog.
- On Windows x86-64, `anu.rs` verifies that `build` emits PE32+, that a generated program runs natively and prints exact rational results, and that `anu run` executes that PE directly. It checks seven byte-identical self-hosted PE generations after the Rust bootstrap; generation seven must compile and run control-flow, array, AVX2-fill, AVX2-copy, and rational smoke programs. It also checks `system::argument_count` with and without arguments and `system::argument_byte` for ASCII, spaces, multibyte UTF-8, end offsets, out-of-range indexes, and no arguments. The Windows backend uses Win32 console, heap, command-line parsing, and UTF-16-to-UTF-8 conversion APIs.
- `rattle_comparison.rs` contains the Linux ELF research harness for seed/generation, generated arithmetic, evaluator, and grammar-mutation comparisons. It is not part of the required Windows CI path. The Windows comparison runs the 17 shared runtime fixtures through Anu, `rustc`, and Rattle-Wins-11. The Linux harness additionally checks generator reproducibility and grammar classification; it is a bounded regression corpus, not unrestricted fuzzing or a full-language oracle.
- `core/` contains the supported-core examples, error cases, deliberately forbidden-language fixtures, and `09-checker.anu`, an Anu-written checker for the documented core grammar.
- The Windows comparison prints a PASS line per fixture after checking status, stdout, and stderr against both reference compilers. Run `cargo test -- --nocapture` to see the reports and capability matrix; CI uses this option too.
- `cargo test` checks every top-level `core/*.anu` and `core/errors/*.anu` fixture against explicit acceptance expectations in `anu.rs`, including known limits of partial type checking. Every fixture in `core/forbidden/` must be rejected with a source-line and byte-column diagnostic. Detected type mismatches also report expected and actual types; other type errors may still be less specific. Update expectations when adding a fixture or expanding compiler support; this matrix records current compiler behavior, not a proof of all language behavior.
- Print the fixture-by-fixture compiler capability matrix with `cargo test --test anu capability_matrix -- --nocapture --test-threads=1`. It lists accepted and rejected examples and per-group totals for the supported core, partial type checker, and forbidden language forms. The report distinguishes the Windows PE backend from the Linux x86-64 self-hosted compiler; other host platforms are not claimed as supported.
- `rattle/` contains the shared source fixtures. The required Windows harness runs 17 of them through Anu, `rustc`, and Rattle-Wins-11; it compares runtime status, stdout, and stderr. The Linux research harness additionally runs the seed and self-hosted generations and the generated arithmetic/evaluator/grammar-mutation cases. The Rattle test adds its required Rust dialect declaration. The Windows Rattle port uses `--unproved`, so these are runtime comparisons, not formal proofs.
- `benches/compiler_comparison.rs` is a standalone Linux x86-64 benchmark, not part of `cargo test`. It measures compile latency, executable process runtime, and output size for shared workloads; see [compiler benchmarks](../docs/COMPILER-BENCHMARKS.md).
- `semantics/` contains executable cases for the language behavior documented in the [language reference](../docs/reference/language.md).
- `rattle_windows_comparison.rs` builds and runs 17 shared fixtures with Anu, `rustc`, and pinned Rattle-Wins-11; it compares process status, stdout, and stderr. The Windows port requires `--unproved`; this checks runtime parity, not proof. Set `RATTLE_WINDOWS_RUNNER` to the kit's `bin\rattle-run.ps1`. CI downloads release `v0.1.0-win` and verifies SHA-256 `ed61e27143a67f196738e8f16d8bd760f8b6fa56cfdb96319f2e3a526c577673`. Run it directly with `cargo test --locked --test rattle_windows_comparison -- --nocapture`.
- `gpu_backend.rs` checks the isolated sm_61 PTX XOR kernel against the scalar CPU result, exercises a deliberately unavailable GPU fallback, and uses the installed driver when a compatible CUDA device is present. This backend is not part of Anu language semantics or automatic code offload.
- `architecture/` contains allowed, forbidden, and unclassified module dependency fixtures for the repository-side checker described in [module dependency contracts](../docs/ARCHITECTURE-CONTRACTS.md). Run `bash scripts/test-module-boundaries.sh`; the checker recognizes only the documented import/declaration forms and does not guarantee compiler behavior.
- `verification/` contains Rattle proof cases and the Linux/Bazel proof runner. They are not run by the required Windows CI: the Windows Rattle kit uses `--unproved` and does not discharge theorem obligations. Keep runtime comparison results separate from proof results. A witness demonstrates one concrete call satisfying a function's requirements; it does not prove the compiler or all program behavior.

Run the required compiler integration and Windows comparison tests from the repository root with `cargo test`. For a fresh Windows Rattle setup, set `RATTLE_WINDOWS_RUNNER` to the installed `bin\rattle-run.ps1` path. The Windows comparison compiles the shared corpus with Anu, `rustc`, and Rattle-Wins-11. The Linux ELF harness and proof runner remain separate platform-specific research tools.

```powershell
$env:RATTLE_WINDOWS_RUNNER = 'C:\path\to\rattle-win\bin\rattle-run.ps1'
cargo test --locked --test rattle_windows_comparison -- --nocapture
```

The comparison is behavioral: the Windows Rattle runner builds with `--unproved`, so it does not prove the fixtures. The Linux seed and proof maintenance workflows are not required to run the Windows suite.
