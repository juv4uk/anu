# Anu guarantees and trust boundaries

[Ukrainian version](GUARANTEES.uk.md)

This page separates behavior that is enforced by the current Anu toolchain from assumptions that remain trusted.

## Enforced behavior

On native Linux x86-64, `ANU_COMPILE_MEMORY_LIMIT_BYTES` optionally lowers the self-hosted compiler process's `RLIMIT_AS` soft limit for `anu check`, `anu build`, and `anu run`. It must be a positive integer number of bytes and is unset by default. Tests check compilation with 256 MiB, rejection of zero, and failure with 1 byte. `RLIMIT_AS` limits virtual address space, not physical RAM; this does not limit the Rust CLI host or source preparation.

The standard CLI injects `lib/fraction.anu` and compiles unsuffixed numbers as exact rational values with dynamically growing magnitudes. There is no fixed bit-width limit; values are limited by available process memory. A `Big` uses inline storage when its capacity is at most four limbs; larger buffers use the heap. Heap buffers, including intermediate values, are not reclaimed until process exit, so repeated arithmetic on sufficiently large values can exhaust a configured data limit. On Linux x86-64, the allocator checks whether the kernel granted a requested `brk` increase and stops if it did not. Integration tests check that a small rational program succeeds under 16 MiB and that 200,000 repeated additions of `0.1` produce `200001/10` under a 256 KiB `RLIMIT_DATA` limit. A separate test checks failure with status 101 when a 1-byte limit denies heap growth. Available memory, overcommit, and operating-system OOM termination remain controlled by the operating system. Explicit integer types keep fixed-width behavior. Rational division by zero, integer overflow, out-of-bounds array access, and a failed `assert!` stop the program. Plain optimized `rustc` builds need overflow checks enabled explicitly.

On Windows x86-64, the Rust-hosted backend emits native PE32+ executables. Integration tests validate the PE header, run a generated program natively, verify console output and exact rational arithmetic, exercise `anu run` without WSL, and check `system::argument_count` and UTF-8 `system::argument_byte` behavior with, without, and beyond the bounds of arguments. Windows obtains arguments through the operating system's command-line parser, converts each UTF-16 argument to UTF-8, and returns zero for an invalid index or byte offset. This selected-path coverage does not establish support for all system APIs.

On native Linux x86-64, `ANU_COMPILE_TIMEOUT_MS` optionally limits the self-hosted compiler process used by `anu check`, `anu build`, and `anu run`. It must be a positive integer number of milliseconds. On expiry, the compiler process is killed, emits `compilation timed out after <milliseconds> ms`, and the command fails. This timeout is unset by default and does not limit Cargo/build-script resources. `ANU_RUN_TIMEOUT_MS` separately limits the wall-clock time of the generated child process launched by `anu run`; on expiry, the host kills that child, emits `execution timed out after <milliseconds> ms`, and the Anu CLI returns status 124. `ANU_RUN_MEMORY_LIMIT_BYTES` optionally lowers that child's `RLIMIT_DATA` soft limit, and `ANU_RUN_STACK_LIMIT_BYTES` optionally lowers its `RLIMIT_STACK` soft limit. Both must be positive integer byte counts and are unset by default. They do not limit direct execution of a built file or Windows/WSL. `RLIMIT_DATA` does not bound stack or all mapped memory; `RLIMIT_STACK` does not bound total memory or aggregate child processes. Neither is a total-memory or sandbox limit; general OOM behavior remains outside this contract.

Integer conversions do not silently narrow. The [Rattle verification corpus](../tests/verification/README.md) runs in the Linux `Linux check` proof job. Its separate differential harness uses `--unproved` and does not discharge contracts; the proof corpus covers selected functions and does not prove the compiler.

## Trusted components

The current toolchain still trusts:
- `rustc` for compiling the Rust host and the stage-0 bootstrap; it does not type-check Anu source;
- `language/compiler.anu`, which emits machine code but is not itself proved;
- the operating system's PE loader and Win32 console/heap APIs for generated Windows programs;
- Linux x86-64, Windows x86-64, and the processors that execute generated programs.

## What is not guaranteed

The compiler's self-reproduction does not prove its correctness. The current Rust integration tests cover the CLI, supported integer programs, rational runtime behavior, and selected native Windows PE output, but do not prove compiler correctness. The self-hosted compiler checks only a subset of Rust's type rules; `anu build` does not provide full Rust type or borrow checking.

Unbounded stack exhaustion, timing when no timeout is configured, total memory consumption, side channels, hostile code, and a compromised build machine are outside the current guarantees. On native Linux x86-64, `ANU_COMPILE_TIMEOUT_MS` and `ANU_COMPILE_MEMORY_LIMIT_BYTES` can limit the self-hosted compiler invoked by `anu check`, `anu build`, and `anu run`; neither constrains the Rust CLI host, expanded-source preparation, or Cargo/build-script compilation. The compiler memory limit is `RLIMIT_AS` virtual address space, not a physical-memory or process-tree limit. `ANU_RUN_TIMEOUT_MS`, `ANU_RUN_MEMORY_LIMIT_BYTES`, and `ANU_RUN_STACK_LIMIT_BYTES` can limit only the generated child process of `anu run`; none constrains built files run directly or Windows/WSL. The runtime memory setting constrains the Linux data segment/`brk` heap, not total resident memory or child-process groups. The runtime stack setting lowers `RLIMIT_STACK`, but stack exhaustion still terminates according to OS behavior; Linux-specific tests check that a simple program succeeds with 8 MiB and recursion fails with 64 KiB, while `anu run` maps child termination by signal to exit status 1. A separate bounded test checks the allocator's deterministic failure when the OS denies `brk` growth; it does not guarantee behavior for general OOM or OS overcommit. When run manually, Rattle proofs cover selected functions, not `main` or the Anu compiler.

See the [language core notes](CORE.md) and [self-hosting record](SELF-HOSTING.md).
