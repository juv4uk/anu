# Anu guarantees and trust boundaries

[Ukrainian version](GUARANTEES.uk.md)

This page separates behavior that is enforced by the current Anu toolchain from assumptions that remain trusted.

## Enforced behavior

In the standard `anu.py` Rust backend, rational division by zero, rational magnitudes beyond 768 bits, integer overflow, out-of-bounds array access, and a failed `assert!` stop the program. The self-hosted compiler rejects default rational values and supports only its documented integer subset. Plain optimized `rustc` builds need overflow checks enabled explicitly.

Integer conversions do not silently narrow. A mixed operation between a built-in typed integer and a rational value produces an exact rational value. Rattle has proved selected procedure contracts recorded in the [verification corpus](../tests/verification/README.md); those proofs establish only the stated assertions and preconditions.

## Trusted components

The current workflow still trusts:
- `rustc` for type checking and borrow checking;
- Python and the form checker in `tools/core_check.py` for rejecting syntax outside the supported language;
- Rattle and the proof obligations selected for translation;
- `language/compiler.anu`, which emits machine code but is not itself proved;
- Linux x86-64 and the processor that execute the generated program.

## What is not guaranteed

The compiler's self-reproduction does not prove its correctness. Differential tests and fuzzing compare explicitly typed integer behavior with `rustc`; default rational arithmetic intentionally differs and has separate regression tests. Testing is not a proof. The self-hosted compiler checks only a subset of Rust's type rules; `anu build` therefore asks `rustc` to check the program first.

Stack exhaustion, timing, memory consumption, side channels, hostile code, and a compromised build machine are outside the current guarantees. Formal proofs cover selected procedures, not `main` or the entire compiler.

See the [language core notes](CORE.md) and [self-hosting record](SELF-HOSTING.md).
