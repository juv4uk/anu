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
cargo clippy --locked --test anu -- -D warnings
cargo test --locked -- --nocapture
```

The Windows suite validates Anu's native PE backend and self-hosted generations; it does not run Rattle. The `Linux check` workflow runs the Linux differential harness and the separate Rattle proof job. The comparison harness uses `--unproved` and checks selected behavior only; formal proof results come from the proof job. See the [test guide](../tests/README.md) for the exact Linux CI paths.

Windows tests also cover the native PE header and execution, exact rational arithmetic, Windows console I/O, and command-line argument access. Generation seven compiles and runs control-flow, array, AVX2-fill, AVX2-copy, and rational smoke programs in its dedicated self-hosting test.

## Linux platform maintenance

The required Anu tests, format, and Clippy jobs run on Windows. The Rattle proof and differential-comparison jobs run on Linux. Linux remains a supported release target, so release packaging still builds and smoke-runs the Linux ELF. The manual seed-refresh workflow also runs on a hosted Linux runner because the checked-in seed is an ELF executable.

The `Linux check` workflow runs formal Rattle proofs and the Linux ELF differential harness. The differential harness uses `--unproved`, so it is behavioral comparison rather than theorem proving. Linux-specific resource-limit fixtures remain separate from the Windows test suite.

The dedicated `self_hosted_generations` benchmark runs on both Windows and Linux x86-64. It measures compiler-source bootstrap transitions and each generation's compile/run behavior on the same fixtures; Windows CI uploads its CSV. See [tests](../tests/README.md), [self-hosting](SELF-HOSTING.md), and [compiler benchmarks](COMPILER-BENCHMARKS.md) for exact boundaries.

## Platform boundary

Windows x86-64 PE is the primary target documented here. Other Windows architectures, cross-compilation, and support for every `system` API are not claimed. `anu run` executes native code with the current user's permissions; it is not a sandbox.
