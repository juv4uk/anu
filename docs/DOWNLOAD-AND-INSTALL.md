# Download and install Anu

[Ukrainian version](DOWNLOAD-AND-INSTALL.uk.md)

Anu provides preview compiler packages for Linux and Windows x86-64. Download a package from [GitHub Releases](https://github.com/juv4uk/anu/releases) and choose the newest preview. Choose:

- `anu-vX.Y.Z-linux-x86_64.tar.gz` for Linux x86-64. It is built on Ubuntu 24.04; older distributions may need a compatible glibc.
- `anu-vX.Y.Z-windows-x86_64.zip` for Windows x86-64.

Each package contains the `anu` CLI, Anu compiler and library sources, the language reference, and license notices. The CLI includes the compiler and default exact-rational module; invoking it does not require Cargo or a Rust toolchain. The source files are provided for inspection and are not a promise that every compiler backend or platform can be rebuilt from this small package alone.

## Linux

Extract the archive, then run the executable from its directory:

```sh
tar -xzf anu-vX.Y.Z-linux-x86_64.tar.gz
cd anu-vX.Y.Z-linux-x86_64
./anu help
./anu check /path/to/program.anu
./anu run /path/to/program.anu
```

## Windows

Extract the ZIP archive and run the CLI in PowerShell:

```powershell
Set-Location .\anu-vX.Y.Z-windows-x86_64
.\anu.exe help
.\anu.exe check C:\path\to\program.anu
.\anu.exe run C:\path\to\program.anu
```

The CLI compiles programs to native Linux ELF or Windows PE executables for the matching host. `anu run` executes generated native code with the current user's permissions. It is not a sandbox; do not run untrusted programs.

## Verify an archive

Download `SHA256SUMS` from the same release next to the archive. On Linux, run `sha256sum -c SHA256SUMS`. On Windows PowerShell, compare the archive's `Get-FileHash -Algorithm SHA256` output with its line in `SHA256SUMS`.

Anu is an experimental research project. The language specification is a draft, and the compiler does not yet provide complete type checking or production security guarantees. See the [language reference](reference/language.md), [guarantees and limits](GUARANTEES.md), and their Ukrainian counterparts.
