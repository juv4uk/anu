# Anu and Rattle: complementary strengths

[Ukrainian version](COMPARISON.uk.md)

> Anu is designed to be read in full. Rattle is designed to prove programs.

Anu is a small Rust subset with one intended spelling for each supported operation, explicit failures, and a compact compiler written in Anu. Its main advantage is that a person or a small AI model can inspect the language rules and compiler without navigating a very large implementation.

Rattle is a separate language and toolchain (Copyright 2026 Anthropic PBC, Apache-2.0). It has a broader implementation, optimization, and proof infrastructure. Anu does not replace it: Anu exposes a deliberately small surface, while selected procedure contracts can be checked by Rattle.

## Where Anu is stronger

- A small, readable language and compiler.
- Explicit runtime stopping for overflow, division by zero, and out-of-bounds access in the Anu toolchain.
- A narrow set of forms intended to be predictable for AI agents.

## Where Rattle is stronger

- A much broader compiler and standard library.
- Formal verification infrastructure, including proofs down to machine-code generation for supported components.
- More mature optimization and lower-level implementation capabilities.

The useful combination is to write small, explicit programs in Anu and use Rattle to prove carefully stated procedure contracts. A proof establishes only the obligations actually written and translated; it does not prove Anu's compiler.

The historical validation log is [available in the research evidence folder](../research/evidence/rattle-validation-2026-12-23.txt). The trust boundary is described in [Anu guarantees](GUARANTEES.md).
