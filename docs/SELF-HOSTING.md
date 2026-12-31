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
and exact-rational smoke programs. Rust is no longer used to compile Windows compiler
generations in this test. The test harness still uses Cargo/Rust to expand the source,
and the standard Windows CLI still has a Rust host; a standalone Rust-free Windows
bootstrap command does not yet exist.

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
output. It also checks the AVX2 fill fixture natively and, when `qemu-x86_64` is installed,
under a CPU model without AVX/AVX2 to exercise the scalar fallback. An optional second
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
AVX2-fill, and AVX2-array-copy smoke programs with exact stdout, zero exit status, and empty
stderr. It does not invoke Cargo or `rustc`, does not depend on the Rust-hosted CLI, and does
not replace the checked-in seed. Seed provenance and refresh review remain separate work.

On a Windows host without Linux or WSL, manually run the `Refresh Anu Linux compiler seed`
workflow. If the checked-in seed is too old to compile the current source, the workflow
temporarily builds the Rust-hosted CLI with `ANU_SKIP_NATIVE_SELFHOST=1` and uses it only
to produce a Linux stage-zero candidate. It then verifies self-hosted generations 1–7,
refreshes the candidate seed, and runs a normal native Cargo build. Download and review the
seed artifact before updating the repository; the workflow does not commit it.

Run the integration and compiler-comparison tests from the repository root:

```powershell
cargo test
```

On Linux x86-64, `cargo test` runs the shared program corpus through the checked-in seed,
self-hosted generations 1–7, `rustc`, and pinned Rattle. Anu checks expected output, exit
status, and stderr for the fixed corpus. The test also builds and runs
`tests/generators/arithmetic.anu`. By default this Anu program emits a 64-operation `u32`
arithmetic program and its expected output. It accepts a seed from 0 to 1,000,000 and an
operation count from 1 to 80; the upper bound keeps generated functions within the compiler's
256-local limit. The Linux harness checks the default program across the seed and generations
1–7. Windows comparison verifies matching reports from the CLI and generation 7, rejects
invalid arguments, and checks the default, a short 5-operation case, and the 80-operation
maximum against the CLI, generation 7, `rustc`, and Rattle-Wins-11. These deterministic cases
are bounded differential tests, not unrestricted fuzzing. The suite also builds and runs
`tests/generators/evaluator_fuzz.anu`, an independent evaluator written in Anu that emits
five default-seed cases with 48 operations each, expected output, generated source, and
expected normal or error termination. The Linux harness checks generated programs with the
seed, generations 1–7, `rustc`, and pinned Rattle. Windows comparison builds the generator
with the CLI and generation 7, checks matching reports with explicit seed/count arguments,
rejects invalid arguments, and checks five generated programs with the CLI, generation 7,
`rustc`, and Rattle-Wins-11. The generator accepts a seed from 0 to 1,000,000 and 1–16 cases.
This is bounded and reproducible, but not proof of
full compiler correctness. The suite also runs `tests/generators/grammar_mutation.anu`:
it emits twelve valid templates and twelve one-token mutations, then checks acceptance,
rejection, and diagnostic lines across the seed and generations 1–7; it also runs the Anu-written
`tests/core/09-checker.anu` on all 24 cases and compares its classification and rejection line.
`rustc` and Rattle confirm acceptance or rejection for the shared Rust-like subset. This is a
bounded template corpus and core-grammar checker, not unrestricted generation or a full-language
oracle. Windows comparison also builds the grammar generator with the CLI and generation 7,
verifies matching output for explicit seeds and template counts, rejects invalid arguments, and
checks all 24 cases with the CLI, generation 7, the Anu core checker, `rustc`, and Rattle-Wins-11.
The Rattle port uses `--unproved`; these compiler classifications are not formal proofs.
For rejected inputs, the harness checks that compiler diagnostic coordinates are within the
source and prints any line mismatch against the core checker. One current case reports line 1,
column 1 in both the CLI and generation 7, while the core checker identifies line 2.
See the [Python tooling migration inventory](PYTHON-TO-ANU.md) for the status of other
former tools.

Windows comparison also runs the parameterized arithmetic generator with seeds from 0 to
1,000,000 and operation counts from 1 to 80. It checks matching reports from the CLI and
generation 7, then compares generated default, short, and maximum programs with `rustc` and
Rattle-Wins-11. The upper bound keeps generated functions within the compiler's local-variable
limit. These deterministic cases are bounded differential tests, not unrestricted fuzzing.

The seeded-bootstrap integration test also verifies that the checked-in seed matches
generation one, and that all seven generated generations are identical. It then compiles and
runs control-flow, array, exact-rational, AVX2-fill, and AVX2 array-copy programs with
generation seven. Both AVX2 fixtures must also produce the same result under QEMU with
AVX/AVX2 disabled.
For the rational case, it supplies the same default
`Fraction` module as the standard CLI and checks that `0.1 + 0.2` prints `3/10` and
`1 / 3 + 1 / 6` prints `1/2`.
See [Anu guarantees](GUARANTEES.md).
