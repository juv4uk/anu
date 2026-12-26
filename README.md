<!-- vyshnia-logo -->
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

This policy applies repository-wide to first-party maintained files, including files under `anu/`, `docs/`, `tests/`, `.github/`, scripts, examples, and build configuration. Third-party vendored material, upstream submodules, generated snapshots, binary fixtures, and historical records are not to be rewritten blindly; preserve provenance and handle any necessary migration explicitly.

See [the Ukrainian version](LANGUAGE-POLICY.uk.md). Repository-wide cleanup is tracked in [ANU-7](https://github.com/juv4uk/anu/issues/759).

## English

**Anu is a language you can read in full. That is why it can be checked.**

> **25 December 2026: the Anu compiler compiled itself.** It is written in Anu and
> emits x86-64 machine code with no C, assembler or linker; the second generation
> matched the first byte for byte. [Record and how to check it](anu/SAMOZBIRANNIA.md) (Ukrainian).

It now builds every example in the repository (`anu.py build`); what it cannot
build yet it refuses with `not yet supported`.

**Language reference:** [English description](anu/ZVIT.en.md) · [Український опис](anu/ZVIT.md).

Anu is a subset of Rust designed on Wirth's principles: every Anu program is a
Rust program. One thing has one way to be written, nothing happens silently, and
the language describes itself (`python anu/anu.py help`).

From the repository root `cargo build --release` builds the Anu compiler and
`cargo test` runs all its tests (Python and `rustc` are needed).

A refusal names the line and column, shows the line and says what to write
instead. Overflow, division by zero and out-of-bounds access stop the program.
Overflow stops it when `anu` or `compiler.anu` builds the program; with plain `rustc -O`
add `-C overflow-checks=on`, or it wraps silently.
Requirements and promises written as plain `assert!` can be proved with Rattle (a
separate language, Apache-2.0). A proof covers only what the `assert!`s say;
`compiler.anu` itself is not proved. [How Anu and Rattle compare](anu/PORIVNIANNIA.md)
(Ukrainian). Status: research draft.

**The old `cml` compiler has moved to SENS.** The multi-target compiler for SENS
moved, with its whole history, to
[SENS, folder `compiler/`](https://github.com/juv4uk/sens/tree/main/compiler) on
22 December 2026, and lives on there. Its code and [old page](docs/CML.md) remain
here because other repositories still refer to them; it is no longer built or
checked automatically here. This repository was
previously named `juv4uk/cml`; it is now about Anu.



