# Python Tooling Migration Inventory

[Ukrainian version](PYTHON-TO-ANU.uk.md)

This inventory records useful first-party Anu tooling that was removed from the
repository and the status of its replacement. It does not claim that every Python
capability has been ported. The migration work is tracked by [issue #779](https://github.com/juv4uk/anu/issues/779).

## Anu compiler and test tools

| Former tool | Purpose | Current disposition |
|---|---|---|
| `anu.py` | Python command-line compiler driver | Replaced by the Rust CLI and Anu command routing in `language/cli.anu`. The native Anu compiler is in `language/compiler.anu`; Rust remains the system host. |
| `run_tests.py`, `tools/test_runner.py`, `tools/testy.py` | Run compiler examples and report test results | Replaced by Cargo integration tests in `tests/anu.rs` and `tests/rattle_comparison.rs`. Process and filesystem orchestration remains in Rust; Anu owns the comparison expectations in `language/rattle-check.anu`. |
| `tools/core.py` | Former Python compiler backend and execution support | Replaced for normal compilation by `language/compiler.anu` and the Rust system host. This does not replace the independent evaluator that `tools/fuzz.py` used. |
| `tools/core_check.py` | Reference parser and checker for the old core | Partly replaced by an Anu-written core checker and the explicit acceptance/rejection matrix in `tests/anu.rs`. The checker is compared with the compiler on a bounded grammar-mutation corpus. |
| `tools/compiler_fuzz.py` | Generate programs and compare Anu output and behavior with `rustc` | Partly replaced by `tests/generators/arithmetic.anu`: it accepts a seed from 0 to 1,000,000 and 1–80 operations (default: seed 44,257 and 64 operations). Windows CI checks reproducible reports across the CLI and generation 7, rejects invalid arguments, and compares generated default, short, and maximum programs with the CLI, generation 7, `rustc`, and Rattle-Wins-11. The bounded corpus and oracle replace only part of the former generator's broader search space. |
| `tools/fuzz.py` | Generate core programs and compare them with an independent Python evaluator, including expected runtime stops | Ported as `tests/generators/evaluator_fuzz.anu`. Its independent Anu evaluator accepts a seed from 0 to 1,000,000 and a case count from 1 to 16; each case has 48 operations and includes expected stdout, generated source, and expected normal or error termination. Windows CI checks matching reports from the Anu CLI and generation 7, then compares five generated programs with the Anu CLI, generation 7, `rustc`, and Rattle-Wins-11. The Linux harness retains the deterministic default corpus. This remains bounded fuzzing, not an unrestricted runner. |
| `tools/verify.py` | Generate grammar-valid and token-mutated inputs; compare the self-hosted checker with the reference checker | Partly ported as `tests/generators/grammar_mutation.anu`: it emits twelve valid templates and twelve one-token mutations, with configurable seed and template count. Windows CI checks reproducibility, argument bounds, acceptance/rejection, and Anu diagnostic coordinates across the CLI, generation 7, and the Anu core checker; it also checks compiler classification with `rustc` and Rattle-Wins-11 for this shared Rust-like corpus. Case 13 exposes a current compiler diagnostic-line mismatch (Anu CLI and generation 7 report line 1; the core checker identifies line 2). Unrestricted grammar generation and an independent Anu reference parser are still missing. |
| `tools/prove.py`, `tools/counterexample.py` | Prepare Rattle proof inputs and summarize counterexamples | Replaced in the maintained proof workflow by `scripts/run-rattle-proofs.sh`, checked-in Rattle cases, and the Anu-owned proof summary/reporting rules. |
| `tools/tokens.py` | Measure source-token cost | One-off research measurement; no maintained test or CI contract currently depends on it. Excluded unless an active token-budget requirement is adopted. |
| `tools/empty_program_size.py` | Measure the size of a minimal executable | Partly covered by `benches/compiler_comparison.rs`, which records executable sizes for maintained workloads. The old standalone measurement is not a compiler correctness check and is not currently required in CI. |

## Excluded Python work

- CML scripts and workflows belong to the separate CML project and are outside the
  Anu compiler-tooling migration.
- Frozen experiments and `research/prototypes/rattle_w0` are historical research
  snapshots, not maintained Anu compiler tools.
- The English-policy checker belongs to repository language-policy work tracked
  separately by #759, not to the Anu compiler's test or runtime logic.
- Vendored or external tools retain their own provenance and licenses; they are not
  first-party porting targets.

## Remaining work

The Anu arithmetic differential generator accepts a seed from 0 to 1,000,000 and an
operation count from 1 to 80; its defaults remain seed 44,257 and 64 operations. Windows CI
compares matching reports from the CLI and generation 7, rejects invalid parameters, and
checks generated default, short, and maximum programs with the CLI, generation 7, `rustc`,
and Rattle-Wins-11. The bounded Anu generator and explicit oracle replace only part of the
former Python generator's broader search space.

The Anu evaluator fuzzer accepts a seed from 0 to 1,000,000 and a case count from 1 to 16;
each case has 48 operations. It is a reproducible bounded corpus, not unrestricted fuzzing.
The grammar-mutation generator uses twelve templates and twelve single-token mutations per
run, with an explicit seed and template count. Its syntax surface remains fixed, so the
generator is configurable but does not yet produce arbitrary grammar-valid programs. An
independent Anu reference parser is still missing. Expand both corpora with
explicit seeds, expected behavior, and minimized reproducers, and coordinate compiler feature
coverage with [issue #755](https://github.com/juv4uk/anu/issues/755) to avoid duplicating its
planned probes.
