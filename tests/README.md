# Tests

[Ukrainian version](README.uk.md)

This directory holds Anu's language test material.

After selecting a built Anu compiler, run `anu test` to execute the `.anu` fixtures with `// output:`
expectations and optional `// input:` data without invoking Cargo. This runs the language fixtures;
the host integration and self-hosting checks below remain separate.

Windows x86-64 is the primary development and required CI platform. Run the ordinary
test suite from PowerShell with `cargo test --locked`; this exercises native PE
generation and execution with the Anu self-hosted compiler. The separate Linux check
workflow runs the Rattle proof corpus and the Linux differential harness; see the
[Linux workflow](../.github/workflows/linux-check.yml) and the
[Windows development guide](../docs/WINDOWS-DEVELOPMENT.md).

The CLI accepts `-` instead of a source path for `check`, `build`, and `run`, reading
the source from stdin. `run -` consumes stdin as source, so the generated program sees
end-of-file on stdin. Integration tests cover `check -`, `build -`, and `run -` on
Windows and Linux.

- `anu.rs` is Cargo's standard Rust integration-test entry point. Its portable tests exercise `check`, `build`, and `run`, including source from stdin, `system::read_some` repeated reads through EOF (600,001 input bytes with a 1,024-byte buffer), process arguments, exact rational arithmetic and growth, division by zero, and unsigned power-of-two arithmetic. On Windows x86-64, it also verifies native PE execution and seven byte-identical self-hosted PE generations after the Rust bootstrap; generation seven must compile and run control-flow, array, AVX2-fill, AVX2-copy, and rational smoke programs. Linux x86-64 additionally runs recursion and rational workloads under `RLIMIT` resource limits and checks the Linux seed bootstrap. Windows does not claim those Linux-specific `RLIMIT` contracts.
- The Windows backend uses Win32 console, heap, command-line parsing, and UTF-16-to-UTF-8 conversion APIs.
- `rattle_comparison.rs` is the Linux x86-64 differential harness. It compares shared fixtures and bounded arithmetic, evaluator, and grammar-mutation cases across the Anu seed and self-hosted generations, `rustc`, and pinned Rattle. Rattle runs with `--unproved`; these behavioral comparisons are not formal proofs.
- `core/` contains the supported-core examples, error cases, deliberately forbidden-language fixtures, and `09-checker.anu`, an Anu-written checker for the documented core grammar.
- The Linux comparison prints a PASS line per fixture after checking status, stdout, and stderr across the Anu compilers, `rustc`, and Rattle. Run `cargo test -- --nocapture` in the configured Linux environment to see the reports; CI uses this option too.
- `cargo test` checks every top-level `core/*.anu` and `core/errors/*.anu` fixture against explicit acceptance expectations in `anu.rs`, including known limits of partial type checking. Every fixture in `core/forbidden/` must be rejected with a source-line and byte-column diagnostic. Detected type mismatches also report expected and actual types; other type errors may still be less specific. Update expectations when adding a fixture or expanding compiler support; this matrix records current compiler behavior, not a proof of all language behavior.
- Print the fixture-by-fixture compiler capability matrix with `cargo test --test anu capability_matrix -- --nocapture --test-threads=1`. It lists accepted and rejected examples and per-group totals for the supported core, partial type checker, and forbidden language forms. The report distinguishes the Windows PE backend from the Linux x86-64 self-hosted compiler; other host platforms are not claimed as supported.
- `rattle/` contains the shared source fixtures used by the Linux differential harness. The harness checks runtime status, stdout, and stderr across the Anu CLI, seed, self-hosted generations, `rustc`, and Rattle, plus generated arithmetic, evaluator, and grammar-mutation cases. This is a bounded regression corpus, not unrestricted fuzzing or a full-language oracle.
- `benches/compiler_comparison.rs` is a standalone Linux x86-64 benchmark, not part of `cargo test`. It measures compile latency, executable process runtime, and output size for shared workloads; see [compiler benchmarks](../docs/COMPILER-BENCHMARKS.md).
- `semantics/` contains executable cases for the language behavior documented in the [language reference](../docs/reference/language.md).
- `rattle_comparison.rs` runs only on Linux x86-64 and is part of the `Linux check` workflow. Its Rattle invocations use `--unproved`, so its output comparisons do not establish theorem proofs.
- `gpu_backend.rs` checks the isolated sm_61 PTX XOR kernel against the scalar CPU result, exercises a deliberately unavailable GPU fallback, and uses the installed driver when a compatible CUDA device is present. This backend is not part of Anu language semantics or automatic code offload.
- `architecture/` contains allowed, forbidden, and unclassified module dependency fixtures for the repository-side checker described in [module dependency contracts](../docs/ARCHITECTURE-CONTRACTS.md). Run `bash scripts/test-module-boundaries.sh`; the checker recognizes only the documented import/declaration forms and does not guarantee compiler behavior.
- `verification/` contains Rattle proof cases and the Linux/Bazel proof runner. The `Linux check` workflow runs the Rattle contract cases and the Anu proof examples; keep those results separate from the behavioral comparison harness. A witness demonstrates one concrete call satisfying a function's requirements; it does not prove the compiler or all program behavior.

Run the Anu compiler integration tests on Windows with `cargo test --locked`. For Rattle,
use the Linux `Linux check` workflow: its `proofs` job runs the formal proof scripts, while
its `compare` job runs the Linux ELF harness with the pinned compiler. The comparison uses
`--unproved` and is behavioral only; it is not a substitute for the proof job.
