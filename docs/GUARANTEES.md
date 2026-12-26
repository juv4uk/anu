# Anu guarantees and trust boundaries

[Ukrainian version](GUARANTEES.uk.md)

This page separates behavior that is enforced by the current Anu toolchain from assumptions that remain trusted.

## Enforced behavior

The Rust CLI uses the self-hosted compiler, which rejects default rational values and supports only its documented integer subset. Integer overflow, out-of-bounds array access, and a failed `assert!` stop the program. Plain optimized `rustc` builds need overflow checks enabled explicitly.

Integer conversions do not silently narrow. The [verification corpus](../tests/verification/README.md) records selected Rattle procedure contracts; the Python proof helper and its CI workflow have been removed, so these proofs are not currently run from this repository.

## Trusted components

The current toolchain still trusts:
- `rustc` for type checking and borrow checking;
- `language/compiler.anu`, which emits machine code but is not itself proved;
- Linux x86-64 and the processor that execute the generated program.

## What is not guaranteed

The compiler's self-reproduction does not prove its correctness. The current Rust integration tests cover the CLI, supported integer programs, and rejection of default rational values, but do not prove compiler correctness. The self-hosted compiler checks only a subset of Rust's type rules; `anu build` therefore asks `rustc` to check the program first.

Stack exhaustion, timing, memory consumption, side channels, hostile code, and a compromised build machine are outside the current guarantees. Historical formal proofs covered selected procedures, not `main` or the entire compiler; they are not currently run from this repository.

See the [language core notes](CORE.md) and [self-hosting record](SELF-HOSTING.md).
