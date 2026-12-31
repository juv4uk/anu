<!-- anu-logo -->
<h5 align="center"><samp>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;,-.&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;,'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;/&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.--'.-'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;.&nbsp;&nbsp;\&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;|&nbsp;&nbsp;'&nbsp;.&nbsp;&nbsp;|&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;\&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;`---'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;.-~~~~~~~~~~~~~~~~~~~~~-.<br>
&nbsp;(&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;)<br>
&nbsp;`-.__.-~~-.__.-~~-.__.--'<br>
&nbsp;|&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;|<br>
&nbsp;|=======================|<br>
&nbsp;|&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;|<br>
&nbsp;|_______________________|
</samp></h5>

# Anu

[Ukrainian translation](README.uk.md)


**Author:** [AHAPXICT](https://github.com/juv4uk)

**Historical tool-attribution correction:** [owner statement](docs/AUTHORSHIP-ATTRIBUTION-CORRECTION-2026-12-23.md).

**A small language for AI agents.**

**Preview downloads:** [Linux x86-64 and Windows x86-64 releases](https://github.com/juv4uk/anu/releases) · [installation guide](docs/DOWNLOAD-AND-INSTALL.md) ([Українською](docs/DOWNLOAD-AND-INSTALL.uk.md)).

## Repository language policy

English is the canonical language of this repository's files, paths, source comments, identifiers used for tooling, technical communication, and primary documentation. Anu is designed first for AI agents: consistent, direct English helps even small and less capable models understand the project and produce correct Anu code.

For every maintained documentation item:
- Keep the canonical document in an English-named file, normally `NAME.md`.
- Put the complete Ukrainian version in a separate sibling file, normally `NAME.uk.md`.
- Do not mix English and Ukrainian sections in the same canonical document.
- Keep the two files semantically aligned; English is authoritative if a mismatch is found, and the mismatch must be corrected in the Ukrainian counterpart.

For source and project files:
- Use clear English names for files, directories, modules, symbols, and generated artifact names. Do not use Ukrainian transliteration as a substitute for English names.
- Write source-code comments, doc comments, test descriptions, diagnostic text, commit messages, issue titles/bodies, and pull-request text in English.
- Keep the language syntax itself separate from the repository's communication language. Do not change Anu keywords, syntax, or source alphabet unless the owner explicitly approves that language-design change.
- Ukrainian text is allowed in Ukrainian documentation counterparts (`.uk.md`) and in deliberate test fixtures whose purpose is to test Unicode, localization, or Ukrainian text. Such fixture content must not become an accidental source-comment or filename convention.

This policy applies to maintained Anu files at the repository root and to Anu's `docs/`, `.github/`, scripts, examples, tests, and build configuration. The former CML project is isolated under `cml/` as a separate archive; its preserved source tree and historical workflows are not part of Anu's active source or CI. Third-party vendored material, upstream submodules, generated snapshots, binary fixtures, and historical records must not be rewritten blindly; preserve provenance and handle any necessary migration explicitly.

See [the Ukrainian version](docs/LANGUAGE-POLICY.uk.md). Repository-wide cleanup is tracked in [ANU-7](https://github.com/juv4uk/anu/issues/759).

## English

**Anu is a language you can read in full. That is why it can be checked.**

> **25 December 2026: the Anu compiler compiled itself.** It is written in Anu and
> emits x86-64 machine code with no C, assembler or linker; the second generation
> matched the first byte for byte. [self-hosting record](docs/SELF-HOSTING.md) and its [Ukrainian translation](docs/SELF-HOSTING.uk.md).

The standard CLI injects the Anu `lib/fraction.anu` module and compiles exact
rational literals and arithmetic. Fraction magnitudes use dynamically growing
base-4096 `u12` limbs with no fixed bit-width limit; explicitly typed integers
keep fixed-width semantics. Values are limited by available process memory.
Unsupported features are rejected with `not yet supported`.

**Language reference:** [English description](docs/reference/language.md) · [Ukrainian description](docs/reference/language.uk.md).

**For agents:** [skills/](skills/README.md) - how to write Anu, compute with it and change the compiler; every example there is run by the tests.

**For AI agents:** start with the [concise quickstart](docs/AI-QUICKSTART.md) and its
[Ukrainian translation](docs/AI-QUICKSTART.uk.md), then use the reference for details.

Anu uses a small Rust-like syntax designed on Wirth's principles. Unsuffixed
numbers are exact rational values by default; the CLI connects them to the
self-hosted Anu compiler through `lib/fraction.anu`. Computed values can grow
beyond 768 bits until the process cannot obtain more memory. One thing has one
way to be written, nothing happens silently, and the language describes itself
with `cargo run -- help`.

On Windows, run the CLI from the repository root in PowerShell:

```powershell
cargo run -- help
cargo run -- check path/to/program.anu
cargo run -- build path/to/program.anu output
cargo run -- run path/to/program.anu
```

Command routing is implemented in Anu in `language/cli.anu`; the Rust host in
`src/main.rs` provides filesystem and process operations. Windows x86-64 is the
primary local development and user platform. Its Rust-hosted Anu compiler backend
emits native PE32+ executables, and `anu run` executes them directly without WSL.
Generated Windows programs support console input/output, exact rationals,
`system::argument_count`, and `system::argument_byte`; Windows arguments are
converted from UTF-16 to UTF-8 before `argument_byte` returns a byte. The CLI does
not depend on a Bash wrapper. See the [Windows development guide](docs/WINDOWS-DEVELOPMENT.md).

Linux x86-64 remains a supported release target. The `Anu core` workflow validates
native PE self-hosting on Windows; the separate `Linux check` workflow runs Rattle
proof cases and the Linux differential comparison with `rustc` and Rattle. The
comparison uses `--unproved`, so it checks selected behavior but does not prove
programs. Linux release packaging still validates its ELF build, and the standalone
seed-refresh workflow remains a Linux maintenance task.

## What it can do already

- **Physics in the language.** `lib/gravity.anu` moves bodies by their real GM in integers. A hundred years of the
  Sun, the planets and the Moon, the Moon is 1.14 minutes of arc from NASA JPL Horizons and the planets 0.23 at most
  ([century.anu](examples/physics/century.anu)). [sky_now.anu](examples/physics/sky_now.anu) tells where they are
  now and where to look from your place.
- **Exact time and a built-in clock.** `system::clock()` and `mod time;`: TAI in seconds and attoseconds, UTC with
  its leap seconds ([leap_second.anu](examples/leap_second.anu)).
- **All the cores and the graphics card.** `system::parallel_map` and `system::parallel_each` share work between
  threads; `system::gpu_map` runs the same function on an NVIDIA card with CUDA on Windows, and the processor does
  it when the card cannot ([language reference](docs/reference/language.md)).
- **One function on the processor, the card and an FPGA.** [examples/together](examples/together/README.md) turns
  a function into a circuit that gives the same bits. It is checked in a simulator and fits the Tang Primer 25K by
  synthesis; it has not been loaded onto a board.
- **Zdohad.** A small model of the sky that learns, written in Anu ([examples/zdohad](examples/zdohad)).

## Cargo CLI and verification package

The Cargo package builds the CLI and runs integration and compiler-comparison tests:

- `Cargo.toml` and `Cargo.lock` — package manifest and lockfile.
- `build.rs` — the default Cargo build script.
- `src/main.rs` — the default binary target, named `anu`.
- `tests/anu.rs` — an automatically discovered Rust integration test.

Cargo discovers these targets from their conventional paths. Release builds keep
overflow checks enabled as an explicit safety setting.

A refusal names the line and column, shows the line and says what to write
instead. Rational division by zero and failure to obtain more heap memory stop
the program; supported integer overflow and out-of-bounds access also stop it.
The Python translator for Rattle proofs has been removed. Linux CI runs Rattle proof
cases for selected contracts and Anu examples; its separate compiler comparison uses
`--unproved` and checks behavior only. Neither proves `language/compiler.anu`.
[Anu and Rattle comparison](docs/COMPARISON.md) and its
[Ukrainian translation](docs/COMPARISON.uk.md). Status: research draft.

**CML is separated from Anu.** Its preserved source tree, build manifest, tests,
research, and remaining historical workflows are under `cml/`; Python-based
scripts and workflows have been removed. The active project moved,
with its history, to [SENS, folder `compiler/`](https://github.com/juv4uk/sens/tree/main/compiler)
on 22 December 2026. The preserved description is [cml/docs/CML.md](cml/docs/CML.md),
and its independent build manifest is `cml/Cargo.toml`. The SENS submodule is
checked out at `cml/external/sens`; its declaration stays in the repository-root
`.gitmodules` because Git requires that file at the root. Archived workflows in
`cml/.github/workflows/` are not active; GitHub discovers workflows only under
root `.github/workflows/`. The root Cargo package and default project are Anu.
This repository was previously named `juv4uk/cml`.

## License

The author's own work is under [VOLNOSTI](LICENSE) ([explanation, in Ukrainian](LICENSE.uk.md)). Work of other
people in this repository stays under their own licenses and notices.

## How we work: Rattle is the teacher

Agents change Anu in a loop: a small example with `assert!`, a verdict from Rattle (proof or counterexample),
a fix. The rule is in [docs/AI-QUICKSTART.md](docs/AI-QUICKSTART.md#rattle-is-the-teacher).

## Repository map

- `src/` — the Rust host for the CLI and the integration-test entry point.
- `tests/` — the language-core examples, semantic regression cases, and proof corpus; see [tests/README.md](tests/README.md).
- `experiments/` — research records and preserved studies of agents, small models, exhaustive checking, and SENS workloads; see [experiments/README.md](experiments/README.md).
- `language/` — the compiler source, built-in system module, and formal grammar.
- `scripts/` — the standalone self-hosting bootstrap and shell helpers for Rattle experiments.
- `examples/` — programs in Anu and small standalone Rattle examples; see [examples/README.md](examples/README.md).
- `lib/` — Anu modules used by programs.
- `docs/` — maintained project documentation, decisions, and language policy.
- `research/` — [research index](research/README.md), technical studies, evidence, and preserved prototypes.
- `generated/` — generated listings and their notices.
- `cml/` — the preserved, separate CML archive; it is not part of the Anu Cargo package.
