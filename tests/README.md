# Tests

[Ukrainian version](README.uk.md)

This directory holds Anu's language test material.

Windows x86-64 is the primary development and required CI platform. Run the ordinary
test suite from PowerShell with `cargo test --locked`; this exercises native PE
generation and execution, and compares shared fixtures with the Anu self-hosted
compiler, `rustc`, and Rattle-Wins-11.
The main Anu test workflow has no Linux-only test job. Linux ELF release and seed
maintenance remain platform-specific build tasks; see the
[Windows development guide](../docs/WINDOWS-DEVELOPMENT.md).

The CLI accepts `-` instead of a source path for `check`, `build`, and `run`, reading
the source from stdin. `run -` consumes stdin as source, so the generated program sees
end-of-file on stdin. Integration tests cover `check -`, `build -`, and `run -` on
Windows and Linux.

- `anu.rs` is Cargo's standard Rust integration-test entry point. Its portable tests exercise `check`, `build`, and `run`, including source from stdin, `system::read_some` repeated reads through EOF (600,001 input bytes with a 1,024-byte buffer), process arguments, exact rational arithmetic and growth, division by zero, and unsigned power-of-two arithmetic. On Windows x86-64, it also verifies native PE execution and seven byte-identical self-hosted PE generations after the Rust bootstrap; generation seven must compile and run control-flow, array, AVX2-fill, AVX2-copy, and rational smoke programs. Linux x86-64 additionally runs recursion and rational workloads under `RLIMIT` resource limits and checks the Linux seed bootstrap. Windows does not claim those Linux-specific `RLIMIT` contracts.
- The Windows backend uses Win32 console, heap, command-line parsing, and UTF-16-to-UTF-8 conversion APIs.
- `rattle_comparison.rs` contains the Linux ELF research harness for seed/generation, generated arithmetic, evaluator, and grammar-mutation comparisons. The Windows comparison runs 20 shared runtime fixtures and five generated evaluator cases through the Anu CLI, self-hosted generation 7, `rustc`, and Rattle-Wins-11. It also checks byte identity for generations 1–7 before using generation 7. The Windows harness runs three configurable arithmetic programs, each with a generated oracle, and checks their output across the same compilers. It runs 24 configurable grammar template/mutation cases through the Anu CLI, generation 7, the Anu core checker, `rustc`, and Rattle-Wins-11; it checks acceptance, rejection, and Anu diagnostic coordinates. These generated corpora are bounded regression tests, not unrestricted fuzzing or a full-language oracle.
- `core/` contains the supported-core examples, error cases, deliberately forbidden-language fixtures, and `09-checker.anu`, an Anu-written checker for the documented core grammar.
- The Windows comparison prints a PASS line per fixture after checking status, stdout, and stderr across the Anu CLI, generation 7, and both reference compilers. Run `cargo test -- --nocapture` to see the reports and capability matrix; CI uses this option too.
- `cargo test` checks every top-level `core/*.anu` and `core/errors/*.anu` fixture against explicit acceptance expectations in `anu.rs`, including known limits of partial type checking. Every fixture in `core/forbidden/` must be rejected with a source-line and byte-column diagnostic. Detected type mismatches also report expected and actual types; other type errors may still be less specific. Update expectations when adding a fixture or expanding compiler support; this matrix records current compiler behavior, not a proof of all language behavior.
- Print the fixture-by-fixture compiler capability matrix with `cargo test --test anu capability_matrix -- --nocapture --test-threads=1`. It lists accepted and rejected examples and per-group totals for the supported core, partial type checker, and forbidden language forms. The report distinguishes the Windows PE backend from the Linux x86-64 self-hosted compiler; other host platforms are not claimed as supported.
- `rattle/` contains the shared source fixtures. The required Windows harness runs 20 of them through the Anu CLI, self-hosted generation 7, `rustc`, and Rattle-Wins-11; it compares runtime status, stdout, and stderr. It also runs the Anu arithmetic, evaluator, and grammar-mutation generators with explicit seed/count arguments; generated arithmetic is checked with its oracle across four compiler paths, and the grammar corpus checks 24 cases against the CLI, generation 7, the Anu core checker, `rustc`, and Rattle-Wins-11. The Linux research harness additionally runs the seed and all self-hosted generations, the arithmetic generator, and grammar-mutation cases. All Rattle sources declare the Rust dialect; direct PATH builds also declare `x86_64-windows`, while the pinned runner selects its Windows target itself. Both Windows routes use `--unproved`, so these are compilation/runtime comparisons, not formal proofs.
- `benches/compiler_comparison.rs` is a standalone Linux x86-64 benchmark, not part of `cargo test`. It measures compile latency, executable process runtime, and output size for shared workloads; see [compiler benchmarks](../docs/COMPILER-BENCHMARKS.md).
- `semantics/` contains executable cases for the language behavior documented in the [language reference](../docs/reference/language.md).
- `rattle_windows_comparison.rs` builds and runs 20 shared fixtures with the Anu CLI, self-hosted generation 7, `rustc`, and Rattle-Wins-11; it checks generations 1–7 for byte identity and compares runtime status, stdout, and stderr. The same test exercises the configurable grammar-mutation corpus against Anu's core checker and all four compiler paths. Compiler diagnostic coordinates are checked against the source. The Windows Rattle port requires `--unproved`; this checks runtime/compiler acceptance parity, not proof. Set `RATTLE_WINDOWS_RUNNER` to the kit's `bin\rattle-run.ps1` when using the pinned wrapper. CI downloads release `v0.1.0-win` and verifies SHA-256 `ed61e27143a67f196738e8f16d8bd760f8b6fa56cfdb96319f2e3a526c577673`. Run it directly with `cargo test --locked --test rattle_windows_comparison -- --nocapture`.
- `gpu_backend.rs` checks the isolated sm_61 PTX XOR kernel against the scalar CPU result, exercises a deliberately unavailable GPU fallback, and uses the installed driver when a compatible CUDA device is present. This backend is not part of Anu language semantics or automatic code offload.
- `architecture/` contains allowed, forbidden, and unclassified module dependency fixtures for the repository-side checker described in [module dependency contracts](../docs/ARCHITECTURE-CONTRACTS.md). Run `bash scripts/test-module-boundaries.sh`; the checker recognizes only the documented import/declaration forms and does not guarantee compiler behavior.
- `verification/` contains Rattle proof cases and the Linux/Bazel proof runner. They are not run by the required Windows CI: the Windows Rattle kit uses `--unproved` and does not discharge theorem obligations. Keep runtime comparison results separate from proof results. A witness demonstrates one concrete call satisfying a function's requirements; it does not prove the compiler or all program behavior.

Run the required compiler integration and Windows comparison tests from the repository root with `cargo test`. The comparison uses `rattle.exe` and `build.ps1` from the same PATH directory when both are available. Otherwise, set `RATTLE_WINDOWS_RUNNER` to the installed `bin\rattle-run.ps1` path. The Windows comparison compiles the shared corpus and generated evaluator/grammar cases with the Anu CLI, self-hosted generation 7, `rustc`, and Rattle-Wins-11. The Linux ELF harness and proof runner remain separate platform-specific research tools.

```powershell
$env:RATTLE_WINDOWS_RUNNER = 'C:\path\to\rattle-win\bin\rattle-run.ps1'
cargo test --locked --test rattle_windows_comparison -- --nocapture
```

The comparison is behavioral: both Windows Rattle build routes use `--unproved`, so they do not prove the fixtures. The Linux seed and proof maintenance workflows are not required to run the Windows suite.
