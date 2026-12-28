# External analysis of Anu — 28 December 2026

[Ukrainian version](EXTERNAL-ANALYSIS-2026-12-28.uk.md)

This note records an independent reading of the Anu repository on 28 December 2026.
It is not a project specification and does not change language rules.

## Summary

Anu is a small programming language designed primarily for AI agents.
It follows Wirth-style principles: a deliberately restricted Rust-like surface,
one clear way to express each supported operation, explicit errors, and a short
specification that a model can read in full.

Default numeric semantics differ from Rust. Unsuffixed numbers are exact
rational values (`Fraction`). Explicit integer types and suffixes keep
fixed-width checked arithmetic. The standard CLI injects `lib/fraction.anu`
before compilation. Magnitudes grow dynamically (base-4096 `u12` limbs) and
are limited by available process memory.

On 25 December 2026 the Anu compiler, written in Anu, compiled its own source
to a Linux x86-64 ELF and the second native generation matched the first
byte for byte. The Cargo build on Linux now constructs and verifies six
identical self-hosted generations from a checked-in seed and embeds generation 6.
Windows x86-64 uses a Rust-hosted backend that emits PE32+.

The former CML multi-target compiler was moved to the SENS repository on
22 December 2026 and remains archived under `cml/` in this tree.

## Design goals observed

- Readable by small models: English canonical documentation, separate Ukrainian
  counterparts, no mixed-language canonical files, no transliterated identifiers.
- Explicit failure: unsupported forms are rejected with `not yet supported`;
  integer overflow, out-of-bounds access, rational division by zero, and failed
  `assert!` stop the program.
- Self-description: `anu help` and the language report define the surface.
- Minimal surface: no `for`, no trailing-expression return, no silent narrowing
  (`as` replaced by widening-only `T::from`), only `while` for loops.

## Implementation status

| Area | Status |
|------|--------|
| Language core (variables, control, structs, arrays, modules, borrows) | Present and tested |
| Exact rational arithmetic (default) | Present; CLI injects fraction module |
| Self-hosted compiler (Linux x86-64 ELF) | Achieved 2026-12-25; generations 1–6 verified identical |
| Windows PE32+ backend | Present via Rust host |
| Formal grammar | `language/grammar.ebnf` |
| Rattle proof contracts (selected) | 10 executable packages in Linux CI |
| Full compiler correctness proof | Not claimed |
| Cross targets beyond x86-64 Linux/Windows | Not claimed |

## Repository layout (relevant parts)

- `language/compiler.anu` — self-hosted compiler source
- `language/system.anu`, `language/cli.anu` — system module and command routing
- `lib/fraction.anu` — exact rational implementation used by the CLI
- `src/main.rs` + `build.rs` — Rust host and Linux self-hosting bootstrap
- `tests/core/` — language examples and regression cases
- `docs/` — canonical English documentation with `.uk.md` translations
- `docs/reports/` — dated measurement and analysis notes
- `cml/` — archived former CML project

## Trust boundaries (as stated by the project)

The self-reproduction of the compiler does not prove its correctness.
The Rust host, the operating-system loaders, and the hardware remain trusted.
Selected Rattle contracts cover individual procedures, not `main` or the
compiler itself. Memory and stack limits are operating-system behaviour;
optional `ANU_*_LIMIT_*` environment variables provide additional soft limits
on Linux for the self-hosted compiler and for programs launched by `anu run`.

## Licence

The root `LICENSE` is the short Ukrainian text titled ВОЛЬНОСТІ.

## Notes on this analysis

The reading was performed against the public repository state on 28 December 2026.
No private data, secrets, or local working trees were used.
This file is an external observation only; it does not amend the language
specification or the project's own guarantees.
