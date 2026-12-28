# Anu — Agent Guide

[Ukrainian version](AGENTS.uk.md)

## What this project is

Anu is a small programming language for AI agents. It is designed so that even a small language model can read the rules, understand valid programs, and produce correct code without guessing.

Anu is not designed as a human-first language. Its main users are AI agents. The main project documentation is in English; complete Ukrainian translations are provided in separate `.uk.md` files.

Anu has deliberately small Rust-like syntax, developed in the spirit of Niklaus Wirth. Its default numeric semantics differ from Rust: unsuffixed numbers are exact rational values.
- one clear way to express each supported operation;
- explicit behavior and explicit errors;
- a small grammar and a short specification;
- predictable types, memory, and execution;
- no silent acceptance of unsupported or invalid programs.

The language is defined by its specification and grammar, not by accidental behavior in the compiler. The compiler must reject unsupported forms clearly. It must not silently skip them or generate code with different meaning.

## Where to start

Read these files in this order:

1. [README.md](README.md) — project purpose and current overview.
2. [docs/WINDOWS-DEVELOPMENT.md](docs/WINDOWS-DEVELOPMENT.md) — primary native Windows development workflow.
3. [docs/CORE.md](docs/CORE.md) — current language core and implementation limits.
4. [docs/reference/language.md](docs/reference/language.md) — English language report.
5. [language/grammar.ebnf](language/grammar.ebnf) — current grammar.
6. [language/compiler.anu](language/compiler.anu) — compiler written in Anu.
7. [src/main.rs](src/main.rs) — the standard Rust binary entry point.
8. [build.rs](build.rs) — the standard Cargo build script.
9. [tests/anu.rs](tests/anu.rs) — the standard Rust integration-test target.
10. [docs/LANGUAGE-POLICY.md](docs/LANGUAGE-POLICY.md) — repository-wide language rules.

The Ukrainian versions are separate files. Open the corresponding `.uk.md` file when a human-language explanation is needed.

## Main project rules

- Keep the language small. Add a feature only when a concrete program needs it and its behavior can be specified and tested.
- Prefer direct rules and simple examples. Avoid idioms, hidden context, clever shortcuts, and ambiguous wording.
- For explicitly typed integer operations that share Rust semantics, compare behavior with `rustc`. Default rational arithmetic deliberately differs and needs its own regression tests.
- Unsuffixed numeric literals are exact rational values; explicit integer types or suffixes select fixed-width integer behavior.
- Unsupported syntax must fail clearly with `not yet supported`.
- Do not change language semantics, keywords, syntax, or source alphabet without the owner's explicit decision.
- Do not claim that a property is proved, supported, self-hosted, or verified unless the repository contains a reproducible test or other direct evidence.

## Build and test

Windows x86-64 with PowerShell is the primary local development platform. Run the normal checks from the repository root:

```powershell
cargo run -- help
cargo run -- check path/to/program.anu
cargo run -- path/to/program.anu
cargo build --release --locked
cargo test --locked
```

The public test entry point is `cargo test --locked`; `tests/anu.rs` exercises the native Windows PE backend on Windows. The package uses Cargo's default target paths: `src/main.rs`, root `build.rs`, and `tests/anu.rs`. The standard CLI injects `lib/fraction.anu` for exact default rational arithmetic; magnitudes grow dynamically and are limited by available process memory, not a fixed bit width. Explicit integer types retain fixed-width behavior. Linux-only seeded self-hosting, Rattle proofs/comparisons, and compiler benchmarks run separately in Linux CI; they are not prerequisites for ordinary Windows development. See [docs/WINDOWS-DEVELOPMENT.md](docs/WINDOWS-DEVELOPMENT.md).

To put a local Windows compiler binary on the current PowerShell process's `PATH`, run this from the repository root:

```powershell
. .\scripts\use-anu.ps1
anu help
```

The helper prefers `ANU_BIN`, then `target\release\anu.exe`, `target\debug\anu.exe`, or an extracted Windows release package. If only a local Windows release ZIP is present, it checks `SHA256SUMS` when available and extracts into `target\agent-tools\anu` without replacing an existing package directory. If no local binary exists, build it with `cargo build --release --locked` and source the helper again. It changes only the current process environment; it does not edit the user or system `PATH`.

Never report a test as passed unless it was actually run and its result was observed. State clearly when a required tool or environment is unavailable.

## Working on tasks

- Work only on current Anu tasks, normally marked with the `anu` label. Older CML/SENS issues and legacy workflows are not Anu tasks; do not revive or modify them unless the owner explicitly asks.
- Take one task at a time. Before editing, read its complete description and comment that you are taking it.
- Only one agent may edit `language/compiler.anu` at a time.
- Keep changes small and focused. Add a regression test for every behavior change.
- Work on the existing `master` branch. Do not create branches, force-push, or rewrite Git history.
- Do not add AI agents or tools as authors or co-authors. Do not add `Co-authored-by` trailers for tools.
- Before creating commits in a clone, run `sh scripts/install-hooks.sh` once. The local `commit-msg` hook removes known software co-author trailers and unmistakable tool promotional bylines. It preserves human co-authors and unrelated commit metadata.
- When finished, report what changed, the commit SHA, tests actually run, and anything not checked.

## Repository language

English is the canonical language for first-party file names, directory names, source comments, code documentation, test names, diagnostics, technical documents, issues, pull requests, and commit messages.

Every maintained technical document has:
- one English-only canonical file, normally `NAME.md`;
- a separate complete Ukrainian translation, normally `NAME.uk.md`.

Do not mix English and Ukrainian in the same canonical document. Write Ukrainian in normal Ukrainian Cyrillic in the separate translation. Never transliterate Ukrainian into Latin characters.

Use simple, direct English. Prefer short sentences, explicit subjects, defined terms, and concrete examples. This is a core engineering requirement: the project must remain usable by small and less capable AI models.

This repository-language policy does not change the Anu programming language. English comments and documentation do not grant permission to Latinize Anu syntax or change its alphabet.

Full rules: [docs/LANGUAGE-POLICY.md](docs/LANGUAGE-POLICY.md). Ukrainian version: [docs/LANGUAGE-POLICY.uk.md](docs/LANGUAGE-POLICY.uk.md).

## Owner, safety, and provenance

- Follow the owner's latest clear instructions. Do not replace them with an agent's assumptions or preferences.
- Be honest about limitations, failures, missing tests, and uncertainty. Do not hide risks or claim work that was not done.
- Respect the rights, safety, and licenses of other people and projects.
- The repository's own work is governed by the root `LICENSE`. Third-party code, dependencies, submodules, and upstream material retain their own licenses and notices.
- Do not change the root license, third-party notices, historical attribution, or ownership records without explicit authorization for that exact change.
- Do not add advertising, promotional text, or tool endorsements to project files, issues, pull requests, or commit messages.

## Project status

Anu is an active research and implementation project. Its compiler, specification, tests, and self-build capabilities are still evolving. Treat every capability as supported only when the current source and reproducible tests demonstrate it.

When in doubt, choose the smallest change that preserves the stated language rules, add a test, and explain the evidence.
