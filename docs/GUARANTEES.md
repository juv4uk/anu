# Anu guarantees and trust boundaries

[Ukrainian version](GUARANTEES.uk.md)

This page separates behavior that is enforced by the current Anu toolchain from assumptions that remain trusted.

## Enforced behavior

The standard CLI injects `lib/fraction.anu` and compiles unsuffixed numbers as exact rational values with dynamically growing magnitudes. There is no fixed bit-width limit; values are limited by available process memory. On Linux x86-64, the allocator checks whether the kernel granted a requested `brk` increase and stops if it did not; an integration test sets the data-segment limit to zero and checks exit status 101 with `panicked: assertion failed`. Available memory, overcommit, and operating-system OOM termination are not controlled by Anu. Explicit integer types keep fixed-width behavior. Rational division by zero, integer overflow, out-of-bounds array access, and a failed `assert!` stop the program. Plain optimized `rustc` builds need overflow checks enabled explicitly.

On native Linux x86-64, `ANU_COMPILE_TIMEOUT_MS` optionally limits the self-hosted compiler process used by `anu check`, `anu build`, and `anu run`. It must be a positive integer number of milliseconds. On expiry, the compiler process is killed, emits `compilation timed out after <milliseconds> ms`, and the command fails. This timeout is unset by default and does not limit Cargo/build-script compilation or memory use. `ANU_RUN_TIMEOUT_MS` separately limits the wall-clock time of the generated child process launched by `anu run`; on expiry, the host kills that child, emits `execution timed out after <milliseconds> ms`, and the Anu CLI returns status 124. It is unset by default and does not limit direct execution of a built file, memory use, or Windows/WSL execution.

Integer conversions do not silently narrow. Linux CI runs ten executable contracts from the [Rattle verification corpus](../tests/verification/README.md) with the pinned compiler: six must be proved and four must produce counterexamples. Historical cases without Bazel targets are not automated.

## Trusted components

The current toolchain still trusts:
- `rustc` for compiling the Rust host and the stage-0 bootstrap; it does not type-check Anu source;
- `language/compiler.anu`, which emits machine code but is not itself proved;
- Linux x86-64 and the processor that execute the generated program.

## What is not guaranteed

The compiler's self-reproduction does not prove its correctness. The current Rust integration tests cover the CLI, supported integer programs, and rational runtime behavior, but do not prove compiler correctness. The self-hosted compiler checks only a subset of Rust's type rules; `anu build` does not provide full Rust type or borrow checking.

Stack exhaustion, timing when no timeout is configured, memory consumption, side channels, hostile code, and a compromised build machine are outside the current guarantees. On native Linux x86-64, `ANU_COMPILE_TIMEOUT_MS` can limit the self-hosted compiler invoked by `anu check`, `anu build`, and `anu run`; it does not constrain Cargo/build-script compilation. `ANU_RUN_TIMEOUT_MS` can limit only the generated child process of `anu run`; neither timeout constrains built files run directly, memory use, or Windows/WSL. Linux x86-64 tests check that a recursive program fails under a 256 KiB stack limit; the OS controls the signal and any diagnostic, while `anu run` maps child termination by signal to exit status 1. A separate bounded test checks the allocator's deterministic failure when the OS denies `brk` growth; it does not guarantee behavior for general OOM or OS overcommit. The active Rattle proofs cover selected functions, not `main` or the Anu compiler.

See the [language core notes](CORE.md) and [self-hosting record](SELF-HOSTING.md).
