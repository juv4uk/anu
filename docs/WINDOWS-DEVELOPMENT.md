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

The Windows suite requires the pinned Rattle-Wins-11 runner. Set `RATTLE_WINDOWS_RUNNER` to its `bin\rattle-run.ps1` path before running `cargo test`; for example, use the path where the kit is installed. CI downloads release `v0.1.0-win` and verifies its SHA-256 before testing. The suite compares all 17 shared fixtures between Anu and Rattle-Wins-11, including process status, stdout, and stderr. It invokes Rattle with `--unproved`: Windows runtime comparison does not prove the programs.

Windows tests also cover the native PE header and execution, seven byte-identical self-hosted PE compiler generations after the Rust bootstrap, exact rational arithmetic, Windows console I/O, and command-line argument access. Generation seven compiles and runs control-flow, array, AVX2-fill, AVX2-copy, and rational smoke programs. The shared `rustc` comparison also runs on Windows where supported by the test target.

## Linux-only research checks

Linux remains a supported compatibility and research platform, but it is not required for ordinary Windows development. The following workflows are still Linux x86-64-specific and run in Linux CI:

- The checked-in ELF seed and seven-generation Linux ELF self-hosting/build reproducibility chain. Windows has a separate seven-generation PE self-hosting regression in the native Windows test job.
- Rattle proof contracts and the extended Linux multi-compiler comparison across the ELF seed, Anu generations 1–7, `rustc`, and Linux Rattle. The Windows Rattle kit runs fixtures with `--unproved` and cannot replace formal proof checks.
- The full multi-compiler comparison benchmark.
- The standalone `scripts/bootstrap-self-hosted.sh` seed rebuild and Linux resource-limit regressions.

The dedicated `self_hosted_generations` benchmark runs on both Windows and Linux x86-64. It measures compiler-source bootstrap transitions and each generation's compile/run behavior on the same fixtures; Windows CI uploads its CSV. Use a Linux host only for the Linux-specific checks above. Their results do not replace the native Windows build and tests, and Windows test success does not claim that Linux-only checks were run. See [tests](../tests/README.md), [self-hosting](SELF-HOSTING.md), and [compiler benchmarks](COMPILER-BENCHMARKS.md) for exact boundaries.

## Platform boundary

Windows x86-64 PE is the primary target documented here. Other Windows architectures, cross-compilation, and support for every `system` API are not claimed. `anu run` executes native code with the current user's permissions; it is not a sandbox.
