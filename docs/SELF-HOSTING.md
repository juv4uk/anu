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

## Rust-backed Cargo build

For a native Linux x86-64 Cargo build, `build.rs` now performs and verifies the bootstrap:

1. The build copies the checked-in `generated/anu-seed-linux-x86_64` executable as stage 0.
2. Stage 0 compiles `language/compiler.anu` into stage 1.
3. Stage 1 compiles the same source into stage 2.
4. The build fails unless stages 1 and 2 are byte-for-byte identical Linux ELF files.

The optional Cargo CLI embeds stage 2 and uses it to compile user programs. This path
still needs Rust to build the CLI and system adapter. The checked-in seed is a bootstrap
artifact, not a proof of compiler correctness.

## Rust-free user CLI

On Linux x86-64, use the self-hosted CLI directly from the repository:

```sh
bash scripts/anu.sh help
bash scripts/anu.sh check tests/core/03-control.anu
bash scripts/anu.sh run tests/core/03-control.anu
```

On its first invocation, the script builds two compiler generations from the checked-in
seed and verifies that they match. It then uses the second generation for `check`,
`build`, and `run`, adding `lib/fraction.anu` just like the former standard CLI. These
commands do not invoke Rust or Cargo. They use Bash and standard Linux utilities for the
filesystem and process operations that Anu does not yet provide. The build directory
defaults to `target/anu-self-hosted-cli`; set `ANU_BUILD_DIR` to use another path.
This CLI currently supports Linux x86-64 only.

## Rust-free seeded rebuild

On Linux x86-64, the checked-in standalone Anu seed can rebuild the compiler without
invoking Cargo or Rust:

```sh
bash scripts/bootstrap-self-hosted.sh target/anu-bootstrap
```

The output directory must not already exist. The script appends the same default
fraction module as the standard CLI, builds two native generations from the checked-in
seed, checks their ELF headers, and requires byte-for-byte equality. `generation-two` is
the resulting standalone compiler. This path needs the repository seed and standard
Linux shell utilities, but no Rust compiler or Cargo. To refresh the seed after a compiler
change, first run this check successfully, copy `generation-two` over
`generated/anu-seed-linux-x86_64`, then run the check again with a new output directory.

Run the optional Rust integration and compiler-comparison tests from the repository root:

```powershell
cargo test
```

The Rust-free CLI smoke test is `bash scripts/test-rust-free-cli.sh`; it hides Cargo and
`rustc` from `PATH` and exercises `check`, `build`, and `run`. `cargo test` remains a
separate optional suite for compiler comparisons and Rust-host compatibility. These
checks cover reproducibility and representative execution paths, not full compiler
correctness. The former Python differential tests and proof tools have been removed.
See [Anu guarantees](GUARANTEES.md).
