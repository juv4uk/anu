# Development tools

[Ukrainian version](README.uk.md)

These optional Python utilities support research and verification workflows. The Rust compiler executable and `cargo test` do not invoke them. Run them from the repository root unless a tool's help says otherwise.

- `core.py` and `core_check.py` — former Python backend and reference checker, retained for existing research utilities; they are not the standard compiler path.
- `compiler_fuzz.py` — optional differential probes for the self-hosted compiler against `rustc`.
- `fuzz.py` — generated Anu programs checked against an independent Python evaluator.
- `verify.py` — compares the self-hosted checker with the reference checker.
- `prove.py` and `counterexample.py` — translate selected contracts for Rattle and summarize counterexamples.
- `tokens.py` and `empty_program_size.py` — tokenizer-cost and executable-size measurements.

The tools use source files from `language/`, examples from `tests/`, and modules from `lib/`.