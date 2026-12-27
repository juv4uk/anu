# Anu guarantees and trust boundaries

[Ukrainian version](GUARANTEES.uk.md)

This page separates behavior that is enforced by the current Anu toolchain from assumptions that remain trusted.

## Enforced behavior

The standard CLI injects `lib/fraction.anu` and compiles unsuffixed numbers as exact rational values with dynamically growing magnitudes. There is no fixed bit-width limit; values are limited by available process memory. Explicit integer types keep fixed-width behavior. Rational division by zero or failure to obtain more heap memory, integer overflow, out-of-bounds array access, and a failed `assert!` stop the program. Plain optimized `rustc` builds need overflow checks enabled explicitly.

Integer conversions do not silently narrow. The [verification corpus](../tests/verification/README.md) records selected Rattle procedure contracts; the Python proof helper and its CI workflow have been removed, so these proofs are not currently run from this repository.

## Trusted components

The current toolchain still trusts:
- `rustc` for compiling the Rust host and the stage-0 bootstrap; it does not type-check Anu source;
- `language/compiler.anu`, which emits machine code but is not itself proved;
- Linux x86-64 and the processor that execute the generated program.

## What is not guaranteed

The compiler's self-reproduction does not prove its correctness. The current Rust integration tests cover the CLI, supported integer programs, and rational runtime behavior, but do not prove compiler correctness. The self-hosted compiler checks only a subset of Rust's type rules; `anu build` does not provide full Rust type or borrow checking.

Stack exhaustion, timing, memory consumption, side channels, hostile code, and a compromised build machine are outside the current guarantees. Historical formal proofs covered selected procedures, not `main` or the entire compiler; they are not currently run from this repository.

See the [language core notes](CORE.md) and [self-hosting record](SELF-HOSTING.md).
