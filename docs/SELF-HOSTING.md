# Anu compiler self-hosting record — 25 December 2026

[Ukrainian version](SELF-HOSTING.uk.md)

On 25 December 2026, the Anu compiler, written in Anu, compiled its own source into a Linux x86-64 executable. That executable compiled the same source again and produced the same output byte for byte.

## Reproduction sequence

1. `rustc` compiled `language/compiler.anu` as the bootstrap generation.
2. The bootstrap compiler compiled `language/compiler.anu` into the first native generation.
3. The first native generation compiled the source again.
4. The two native outputs were identical.

The recorded source commit was `4b852cad47e8f424e364a31af853868117e1f0b8`. The source then had 1,886 lines and 52,938 bytes. Both native generations were 58,136 bytes, with SHA-256 `efac1a88449743e28325b16c36b063e92403a2f20f79740f6194b3720e1923dd`.

The run was reproduced on Windows 11 with WSL (Kali Linux), using `rustc 1.101.0`. The same commit also passed the self-build step on GitHub Actions, with both the Rust and Rattle bootstrap routes.

## Current native Linux build

For a native Linux x86-64 Cargo build, `build.rs` now performs and verifies the bootstrap:

1. `rustc` builds a stage-0 compiler from `language/compiler.anu` and `language/system.anu`.
2. Stage 0 compiles `language/compiler.anu` into stage 1.
3. Stage 1 compiles the same source into stage 2.
4. The build fails unless stages 1 and 2 are byte-for-byte identical Linux ELF files.

The Cargo-built Linux CLI embeds stage 2 and uses it to compile user programs. The Rust
stage-0 compiler is still needed to start a clean bootstrap, and Rust still provides
the CLI/system adapter. On Windows and cross-compilation targets, the CLI keeps the
Rust-compiled compiler fallback because the Anu compiler currently emits Linux x86-64
ELF executables. This is a verified self-hosted compiler build, not a fully Rust-free
toolchain or a proof of compiler correctness.

## Rust-free seeded rebuild

On Linux x86-64, an existing standalone Anu compiler can rebuild the compiler without
invoking Cargo or Rust:

```sh
anu build language/compiler.anu target/anu-seed
bash scripts/bootstrap-self-hosted.sh target/anu-seed target/anu-bootstrap
```

The output directory must not already exist. The script appends the same default
fraction module as the standard CLI, builds two native generations from the seed, checks
their ELF headers, and requires byte-for-byte equality. `generation-two` is the resulting
standalone compiler. After the seed exists, this rebuild uses the Anu executable and
standard Linux shell utilities only; the seed command above still requires an existing
CLI build.

Run the current Rust checks from the repository root with:

```powershell
cargo test
```

On native Linux x86-64, `cargo test` also exercises the embedded self-hosted compiler
through the CLI. The integration suite runs the seeded, Rust-free bootstrap script,
checks byte-for-byte parity across additional native compiler generations, then checks
that the last generation compiles and runs control-flow and array examples. Other
platforms check that the compiler source builds into a Linux ELF executable, which they
cannot run locally. These checks cover reproducibility and representative execution
paths, not full compiler correctness. The former Python differential tests and proof
tools have been removed.
See [Anu guarantees](GUARANTEES.md).
