# Anu compiler self-hosting record — 25 December 2026

[Ukrainian version](SELF-HOSTING.uk.md)

On 25 December 2026, the Anu compiler, written in Anu, compiled its own source into a Linux x86-64 executable. That executable compiled the same source again and produced the same output byte for byte.

This record describes the Linux x86-64 seeded self-hosting path. Windows x86-64 is
the primary local development platform and uses the native PE backend; this Linux
bootstrap chain is a separate compatibility and research check, not a prerequisite
for ordinary Windows builds or tests. See the [Windows development guide](WINDOWS-DEVELOPMENT.md).

## Reproduction sequence

1. `rustc` compiled `language/compiler.anu` as the bootstrap generation.
2. The bootstrap compiler compiled `language/compiler.anu` into the first native generation.
3. The first native generation compiled the source again.
4. The two native outputs were identical.

The recorded source commit was `4b852cad47e8f424e364a31af853868117e1f0b8`. The source then had 1,886 lines and 52,938 bytes. Both native generations were 58,136 bytes, with SHA-256 `efac1a88449743e28325b16c36b063e92403a2f20f79740f6194b3720e1923dd`.

The run was reproduced on Windows 11 with WSL (Kali Linux), using `rustc 1.101.0`. The same commit also passed the self-build step on GitHub Actions, with both the Rust and Rattle bootstrap routes.

## Rust-backed Cargo build

For a native Linux x86-64 Cargo build, `build.rs` now performs and verifies the bootstrap:

1. The build copies the checked-in `generated/anu-seed-linux-x86_64` executable as stage 0.
2. Stage 0 compiles `language/compiler.anu` with `lib/fraction.anu` as the
   `__anu_default_fraction` module into stage 1.
3. Stage 1 compiles the same source into stage 2.
4. Stage 2 compiles the same source into stage 3.
5. Stage 3 compiles the same source into stage 4.
6. Stage 4 compiles the same source into stage 5.
7. Stage 5 compiles the same source into stage 6.
8. Stage 6 compiles the same source into stage 7.
9. The build fails unless the checked-in seed and stages 1 through 7 are byte-for-byte
    identical Linux ELF files.
10. Stage 7 compiles and runs `tests/core/03-control.anu`. The build requires a successful
    exit, empty stderr, and exact output `120 5\n`.
11. Stage 7 compiles `tests/self-hosting/rational.anu` with the same default `Fraction`
    module injected by the CLI. The build requires a successful exit, empty stderr, and the
    fixture's exact output, including `0.1 + 0.2` as `3/10` and values larger than `u64`.
12. Stage 7 compiles and runs `tests/self-hosting/avx2-fill.anu`; the build requires exact
    output for all 17 `i32` elements.

The Cargo CLI embeds stage 7 and uses it to compile user programs. The native build also
checks control flow, exact rational arithmetic, and runtime-gated AVX2 array filling. This
path still needs Rust to build the CLI and system adapter. The checked-in seed is a bootstrap
artifact, not a proof of compiler correctness. See [Generation 6](GENERATION-6.md) for its
CPU feature gate and performance limits.

## Standard CLI

Run the CLI from the repository root through Cargo:

```sh
cargo run -- help
cargo run -- check tests/core/03-control.anu
cargo run -- run tests/core/03-control.anu
```

The command policy lives in `language/cli.anu`, while the Rust host supplies filesystem
and process operations. On native Linux x86-64, Cargo builds seven self-hosted compiler
generations and uses the resulting compiler for user programs. On Windows x86-64, the
Rust host compiles the Anu compiler source with PE32+ output enabled; generated programs
run natively and use Windows APIs for console I/O, heap allocation, and command-line
argument access. `system::argument_byte` converts a selected UTF-16 argument to UTF-8
and returns the requested byte; invalid indexes and byte offsets return zero. The
CLI does not use a Bash wrapper. The separate seeded-rebuild check below remains a
Linux-only Bash development tool, not a way to invoke the CLI.

Windows CI also checks a separate PE self-hosting chain from the checked-in
`generated/anu-seed-windows-x86_64.exe` stage-0 compiler. The seed emits generations
one through seven, and the seed and every generation must be byte-for-byte identical.
Generation seven must compile and run control-flow, array, AVX2-fill, AVX2 array-copy,
exact-rational, file-read, and file-write smoke programs. The file-write case checks
binary bytes, a shorter replacement, and an empty truncating write; expected failures
cover missing or unterminated paths and buffer overflow. Rust is no longer used to compile
Windows compiler generations in this test. The test harness still uses Cargo/Rust to expand
the source, and the standard Windows CLI still has a Rust host; the standalone Windows
bootstrap command itself is Rust-free.

## Rust-free seeded rebuild

On Linux x86-64, the checked-in standalone Anu seed can rebuild the compiler without
invoking Cargo or Rust:

```sh
bash scripts/bootstrap-self-hosted.sh target/anu-bootstrap
```

The output directory must not already exist. The script appends the same default
fraction module as the standard CLI, builds seven native generations from the checked-in
seed, checks their ELF headers, and requires the seed and all generations to be
byte-for-byte identical. `generation-seven` is the resulting standalone compiler. It uses
generation seven to compile and run `tests/core/03-control.anu` and
`tests/self-hosting/rational.anu` with the injected `Fraction` module, checking `0.1 + 0.2`
as `3/10` and a value larger than `u64`. Both programs must produce their exact expected
output. It also checks file reads and writes, including binary data, shorter replacement,
empty-file truncation, and expected failures for missing or unterminated paths and buffer
overflow. The AVX2 fill and array-copy fixtures run natively and, when `qemu-x86_64` is
installed, under a CPU model without AVX/AVX2 to exercise the scalar fallback. An optional second
argument can select a candidate seed while refreshing the checked-in seed. This path needs
the repository files and standard Linux shell utilities, but no Rust compiler or Cargo. The
`--refresh-repository-seed` option updates the checked-in seed from the stable generation-two
output only after generations two through seven match and the smoke checks pass; rerun the
normal check with a new output directory afterward.

On Windows x86-64, rebuild the compiler from the checked-in PE seed with PowerShell:

```powershell
.\scripts\bootstrap-self-hosted-windows.ps1 target\anu-bootstrap-windows
```

The output directory must not already exist. An optional second argument selects another
Windows x86-64 PE seed. The script expands compiler modules from `language/`, applies the
same Windows `TARGET_PE` selection as `build.rs`, appends the same default `Fraction` module
as the standard CLI, and passes source and executable bytes
through native process streams so Windows PowerShell does not decode compiler output. It
builds generations one through seven, checks the PE32+ x86-64 format and exact byte identity
against the seed, then uses generation seven to compile and run control-flow, rational,
AVX2-fill, AVX2-array-copy, file-read, and file-write smoke programs with exact stdout, zero
exit status, and empty stderr on success. File I/O cases also check truncation and expected
failure paths. The default invocation does not invoke Cargo or `rustc`, does not depend on the
Rust-hosted CLI, and does not replace the checked-in seed.

When a compiler-source change makes the checked-in PE seed stale, build a Rust-hosted CLI
and refresh only after every PE generation and smoke program passes:

```powershell
cargo build --locked
.\scripts\bootstrap-self-hosted-windows.ps1 target\anu-windows-seed-refresh -RefreshRepositorySeed
.\scripts\bootstrap-self-hosted-windows.ps1 target\anu-windows-seed-verify
```

With `-RefreshRepositorySeed` and no candidate argument, the script uses the Rust-hosted CLI
at `target\debug\anu.exe` to create a PE stage-zero candidate from the expanded compiler
source. It replaces the checked-in seed with generation two only after the candidate matches
generations one through seven and all smoke programs pass. The final run starts from the
refreshed repository seed and verifies it again.

On a Windows host without Linux or WSL, manually run the `Refresh Anu Linux compiler seed`
workflow. If the checked-in seed is too old to compile the current source, the workflow
temporarily builds the Rust-hosted CLI with `ANU_SKIP_NATIVE_SELFHOST=1` and uses it only
to produce a Linux stage-zero candidate. It then verifies self-hosted generations 1–7,
refreshes the candidate seed, and runs a normal native Cargo build. Download and review the
seed artifact before updating the repository; the workflow does not commit it.

Run the Anu integration tests from the repository root:

```sh
cargo test --locked
```

Windows runs the Anu PE and self-hosting integration tests; it does not invoke Rattle.
The Linux `Linux check` workflow sets up pinned Rattle and runs `cargo test`, including
`tests/rattle_comparison.rs`. This bounded differential harness checks shared program
outputs, exit status, and stderr across the checked-in seed, self-hosted generations 1–7,
`rustc`, and Rattle. It also checks a fixed 64-operation `u32` arithmetic program, five
evaluator cases of 48 operations each, and twelve grammar templates with twelve one-token
mutations. The Anu core checker checks all 24 grammar cases; `rustc` and Rattle compare the
shared Rust-like subset. One known diagnostic mismatch reports line 1 in the CLI and
generation 7 but line 2 in the core checker.

Rattle invocations in this differential harness use `--unproved`; the comparisons are
behavioral and do not discharge proof obligations or establish compiler correctness.
Formal Rattle contract cases and Anu proof examples run in the separate `proofs` job of
`Linux check`. Those proofs cover selected procedures, not the Anu compiler. See the
[Python tooling migration inventory](PYTHON-TO-ANU.md) for the status of other former tools.

The seeded-bootstrap integration test also verifies that the checked-in seed matches
generation one, and that all seven generated generations are identical. It then compiles and
runs control-flow, array, exact-rational, AVX2-fill, and AVX2 array-copy programs with
generation seven. Both AVX2 fixtures must also produce the same result under QEMU with
AVX/AVX2 disabled.
For the rational case, it supplies the same default
`Fraction` module as the standard CLI and checks that `0.1 + 0.2` prints `3/10` and
`1 / 3 + 1 / 6` prints `1/2`.
See [Anu guarantees](GUARANTEES.md).
