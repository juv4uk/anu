# CML archive

[Українська версія](README.uk.md)

This directory preserves the former CML project tree as a separate archive. CML's active development moved to the SENS repository, under <https://github.com/juv4uk/sens/tree/main/compiler>, on 22 December 2026.

The preserved Rust sources, tests, scripts, contracts, research, build manifest, lockfile, and historical GitHub workflows are kept together here. The CML Cargo manifest is `Cargo.toml`; its lockfile is `Cargo.lock`.

The SENS submodule is checked out at `external/sens`. Its declaration is stored in the repository-root `.gitmodules`, because Git requires that file at the repository root.

The former workflows are under `.github/workflows/` as historical material within this archive. GitHub Actions only discovers workflows under the root `.github/workflows/`, so the archived CML workflows do not run from this directory.

The root project is Anu. CML's archived sources do not form part of Anu's root Cargo package or its active CI.

## Provenance

Do not rewrite archived source, contracts, test evidence, historical commits, or upstream material as if they belonged to Anu. The SENS submodule retains its own repository history and license notices. The archive has a copy of the repository license for Cargo's `license-file` path.
