# Windows development

[Ukrainian version](WINDOWS-DEVELOPMENT.uk.md)

Windows x86-64 is Anu's primary local development and user platform. Use PowerShell and the native Cargo CLI; the normal build, test, and program-run loop executes directly on Windows.

## Requirements

- Windows x86-64.
- Git for Windows.
- Rustup and Cargo. The repository's `rust-toolchain.toml` selects the project toolchain when a command runs from the repository.
- Visual Studio Build Tools or Visual Studio with the C++ desktop workload and Windows SDK, for the MSVC linker and Windows libraries.
- PowerShell.

## Build and run

From the repository root in PowerShell:

```powershell
rustc --version
cargo --version
cargo build --release --locked
cargo run -- help
cargo run -- check tests\core\03-control.anu
cargo run -- run tests\core\03-control.anu
```

The example prints `120 5`. To emit and run a native Windows executable:

```powershell
cargo run -- build tests\core\03-control.anu target\windows-smoke.exe
& .\target\windows-smoke.exe
```

The Windows backend emits PE32+ and `anu run` launches that executable directly. The Rust host and Cargo remain part of the Windows toolchain; the Anu compiler source selects its Windows code-generation target in this build.

## Add a local compiler to `PATH`

From the repository root in PowerShell, source the helper into the current session:

```powershell
. .\scripts\use-anu.ps1
anu help
```

The helper prefers a local Cargo build in `target\release` or `target\debug`, then an extracted Windows release package. If the repository contains only a Windows release ZIP under `target\release-v*`, the helper verifies it against the adjacent `SHA256SUMS` when present and extracts it under `target\agent-tools\anu`. It sets `ANU_BIN` to the selected executable and changes only this PowerShell process's `PATH`; it does not persist a global PATH change. If no binary is available, run `cargo build --release --locked` and source the helper again.

## Validate changes

The regular Windows validation commands are:

```powershell
cargo fmt --all -- --check
cargo clippy --locked --test anu --test rattle_comparison --test rattle_windows_comparison -- -D warnings
cargo test --locked -- --nocapture
```

The Windows comparison prefers a direct Rattle-Wins-11 build when `rattle.exe` and `build.ps1` are in the same `PATH` directory. Direct source files declare `#![dialect(Rust)]` and `#![targets("x86_64-windows")]`; the pinned runner selects the Windows target itself and receives the Rust dialect declaration. Otherwise, set `RATTLE_WINDOWS_RUNNER` to the kit's `bin\rattle-run.ps1` before running `cargo test`. CI downloads release `v0.1.0-win`, verifies its SHA-256, and uses the pinned runner. The comparison builds self-hosted PE generations 1–7, checks byte identity, and runs all 20 shared fixtures through the Anu CLI, generation 7, `rustc`, and Rattle-Wins-11. It also runs three generated arithmetic programs and checks their oracle output across the same compiler paths, plus 24 generated grammar templates and mutations against the Anu CLI, generation 7, the Anu core checker, `rustc`, and Rattle-Wins-11. It compares process status, stdout, stderr, acceptance, and Anu diagnostic coordinates. Both Rattle routes use `--unproved`; these compiler/runtime comparisons do not prove the programs.

Windows tests also cover the native PE header and execution, exact rational arithmetic, Windows console I/O, and command-line argument access. Generation seven compiles and runs control-flow, array, AVX2-fill, AVX2-copy, and rational smoke programs in its dedicated self-hosting test; the Rattle comparison then compiles and runs the 20 shared fixtures through generation seven.

## Linux platform maintenance

The required Anu test, compiler-comparison, format, and Clippy jobs run on Windows. Linux remains a supported release target, so release packaging still builds and smoke-runs the Linux ELF. The manual seed-refresh workflow also runs on a hosted Linux runner because the checked-in seed is an ELF executable.

The formal Rattle proof corpus and Linux ELF differential harness remain separate research tools; they are not required CI checks. Rattle-Wins-11 runs with `--unproved`, so it provides runtime comparison, not theorem proving. Linux-specific resource-limit fixtures are retained but are not part of the required Windows suite.

The dedicated `self_hosted_generations` benchmark runs on both Windows and Linux x86-64. It measures compiler-source bootstrap transitions and each generation's compile/run behavior on the same fixtures; Windows CI uploads its CSV. See [tests](../tests/README.md), [self-hosting](SELF-HOSTING.md), and [compiler benchmarks](COMPILER-BENCHMARKS.md) for exact boundaries.

## Platform boundary

Windows x86-64 PE is the primary target documented here. Other Windows architectures, cross-compilation, and support for every `system` API are not claimed. `anu run` executes native code with the current user's permissions; it is not a sandbox.
