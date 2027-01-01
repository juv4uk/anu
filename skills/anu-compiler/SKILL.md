---
name: anu-compiler
description: Change the Anu compiler: add a form, a system function or a diagnostic in language/compiler.anu, refresh the Linux seed, keep the tests green.
---

# Changing the compiler

`language/compiler.anu` is one file that is both an Anu program and a Rust program: `rustc` builds it
through `build.rs`, and it builds itself. Write only what both accept (no `as`, `*=`, `break`, `for`).

## Before you start

1. One agent edits `language/compiler.anu` at a time. Say in the chat that you take it, and say when it is
   free.
2. `git pull`; leave uncommitted changes of others alone.

## Where things are

| Change | Place |
|---|---|
| a `system::` function | its name and code in `compiler.anu`; its Rust form in `language/system.anu`; section of the report |
| a diagnostic | say what was wrong and what to write instead; add the case to `skills/anu/references/errors.md` |
| which module may use which | `architecture/module-dependencies.policy` |

## Standard input buffer

`system::read_stdin` reads up to the capacity of its fixed byte buffer (1 to 1,048,576 bytes) and
stops rather than silently truncating input that does not fit.

## Standard output buffer

`system::write_stdout` and `system::write_stderr` accept fixed byte buffers of any supported length;
the compiler must check the requested write length against the actual array capacity.

## Done means

1. `cargo test --locked` passes. It builds the compiler by itself for several generations and compares
   them.
2. The report says the new form, in English and in `language.uk.md`, and a test in `tests/` fails without
   the change.
3. The Linux seed `generated/anu-seed-linux-x86_64` is renewed: run the workflow
   `refresh-anu-seed.yml` (`gh workflow run refresh-anu-seed.yml`), download its artifact, commit it.
4. After the push, `gh run list` is green: `Anu core` and `Linux check` (Rattle proofs, and rustc, Anu and
   Rattle on the same programs).

A new fixture under `tests/rattle/` needs its expected output in `language/rattle-check.anu`; Windows does
not run that check, Linux does.
