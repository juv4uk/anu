# Development tools

[Ukrainian version](README.uk.md)

These Python utilities support the Anu compiler and its verification workflow. Run them from the repository root unless a tool's help says otherwise.

- `core.py` — command implementation behind the root `anu.py` entry point.
- `core_check.py` — reference parser, form checker, diagnostics, and generated language description.
- `test_runner.py` — full language test suite; the root `run_tests.py` wrapper and Cargo integration test call it.
- `compiler_fuzz.py` — differential tests for the self-hosted compiler against `rustc`.
- `fuzz.py` — generated Anu programs checked against an independent Python evaluator.
- `verify.py` — compares the self-hosted checker with the reference checker.
- `prove.py` and `counterexample.py` — translate selected contracts for Rattle and summarize counterexamples.
- `tokens.py` and `empty_program_size.py` — tokenizer-cost and executable-size measurements.

The tools use source files from `language/`, examples from `tests/`, and modules from `lib/`.