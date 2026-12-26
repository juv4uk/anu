# Tests

[Ukrainian version](README.uk.md)

This directory holds Anu's language test material.

- `anu.rs` is Cargo's standard Rust integration-test entry point. It exercises the Rust CLI and self-hosted compiler directly.
- `core/` contains the supported-core examples, error cases, and deliberately forbidden-language fixtures.
- `semantics/` contains executable cases for the language behavior documented in the [language reference](../docs/reference/language.md).
- `verification/` contains proof-oriented examples and inputs for Rattle. These are proof cases, not Rust crates, and they do not prove the Anu compiler itself.

Run the compiler integration tests from the repository root with `cargo test`.
The proof corpus is retained as historical research material; its former Python
translator and CI workflow have been removed.
