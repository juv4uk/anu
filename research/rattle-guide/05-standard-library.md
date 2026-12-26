<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->
[Ukrainian version](05-standard-library.uk.md)

**Inspected code:** Rattle, Copyright 2026 Anthropic PBC, Apache-2.0, commit `964c98a009c6a0d360878e6400a96a7dd45be063`.

# 5. Rattle standard library

Paths `library/...`, `docs/...`, `examples/...`, `tests/...`, and `NOTICE` are relative to the `rattle/` directory in the Rattle repository; `skills/...` is relative to the repository root. Nothing was built or run: this is a source and documentation review.

## Third-party code and licenses

Many files in `library/*/src` are symlinks into `library/third_party/PROJECT/` (on Windows without symlink support, the file is plain text containing one path). Those files remain under their projects' licenses and carry modification notices (`NOTICE:8-22`).

| Directory under `library/third_party` | License according to its files |
|---|---|
| `rust` (`core`, `alloc`, `std`, `arena`) | Apache-2.0 or MIT, Copyright The Rust Project Contributors |
| `mimalloc` (heap), `tokio`, `core-math`, `libm`, `ruint`, `julia` | MIT |
| `hashbrown`, `indexmap`, `itertools`, `once_cell`, `equivalent`, `allocator-api2`, `typed-path`, `wyhash`, `rand_xoshiro`, `bstr` | Apache-2.0 or MIT |
| `llvm-libc` | Apache-2.0 WITH LLVM-exception |
| `arm-optimized-routines` | MIT OR Apache-2.0 WITH LLVM-exception |
| `abseil`, `google-btree` | Apache-2.0 |
| `go` | BSD (Copyright 2009 The Go Authors) |
| `boost`, `sleef` | Boost 1.0 |
| `lambda-rust` | BSD |
| `wide` | Apache-2.0, MIT, or Zlib |
| `postgresql` | the project's own `COPYRIGHT` |

There is also `library/core/src/third_party`: `memchr` (Unlicense or MIT) and Unicode tables (Unicode License v3) (`NOTICE:34-44`).

The code under `examples/zlib` is ported from `lean-zip` (Apache-2.0, Copyright 2026 Kim Morrison; `NOTICE:39-41`). It is under `rattle/third_party`, not the library.

## Crates

| Crate | Contents | src / specs / proofs, lines |
|---|---|---|
| `core` | language essentials, without a heap | 60k / 40k / 150k |
| `alloc` | `Box`, `Vec` | 6k / 3k / 18k |
| `std` | `Arc`, `String`, collections, formatting, `fs`, `io`, `net`, threads, locks | 69k / 16k / 133k |
| `os` | lock, semaphore, thread local | 0.8k / 4k / 10k |
| `heap` | typed allocator with a per-thread heap | 5k / 2.6k / 34k |
| `arena` | one-block bump arena, with `reset` | 0.3k / 0.3k / 3.8k |
| `bump` | global bump allocator, does not free | 157 / 80 / 1.2k |
| `global` | bridge to `#[global_allocator]` | 49 / 83 / 16 |
| `access` | `thread_local!` macro with `replace` | 120 / 1.5k / 0 |

Line counts include linked files and comments. There are several times more proof lines than code lines.

Layer order: `std` sits above `os` and `heap`; all crates depend on `core` (`library/core/README.md:3`, `library/std/README.md:3-5`).

## Differences from Rust

**Language and types**

- The library is written in ordinary Rattle. Only `src/intrinsics.rt` and `src/operations.rt` have no bodies: each call there becomes one MIR operation. The second module is public and entirely `unsafe` (`library/core/README.md:7`).
- A type is linear until it has `Drop`: a value cannot be silently discarded (`library/core/README.md:143`; `skills/rattle/SKILL.md:212-216`).
- There are no unsized types: slices and `dyn` are two-word structs (`library/core/README.md:60,152`).
- Panic terminates the process without unwinding; `catch_unwind` never returns `Err` (`docs/GUIDE.md:234-236`, `library/std/README.md:97`).
- Ordinary Rattle does not check overflow or bounds at runtime: every `a + b` or `xs[i]` becomes a proof goal (`docs/GUIDE.md:199-204`). The Rust dialect (`.rs` or `#![dialect(Rust)]`) panics instead (`tests/dialect/README.md:3`).
- There is no `static mut`, `union`, `asm!`, `core::arch`, procedural macros, or `build.rs`; there is no `std::process::Command` (`docs/GUIDE.md:277`, `library/std/README.md:122`).

**Memory**

- `Allocator` takes size and alignment, not `Layout` (`library/core/README.md:168`).
- An allocator borrows a block and issues one right to free it, for exactly that address, size, and alignment. This right exists only in proofs (`library/core/README.md:9`, `library/global/src/lib.rt`).
- There are `try_push`, `try_insert`, `try_resize`, and similar methods: on insufficient capacity they return `Err`; the other methods abort the program (`library/alloc/README.md`; `library/std/README.md:12`).
- `slot::Slot<T>` is storage for a value without an “occupied” flag. Whether it contains a value is known only to the contract: `get` and `take` require `IsFull` (`library/core/src/slot.rt:16-86`).

**Threads and I/O**

- A `Mutex` can have a level. Then `lock` terminates under fair scheduling, and the same order of levels rules out deadlock, including on `join` (`library/std/README.md:18-19`).
- `lock` and `join` do not return `Result` (`library/std/README.md:143`).
- Every system call is written to a log, and a contract can refer to it (`requires io`, `ensures io`, `always io`). A `File` owns its part of the log (`library/std/README.md:13-15`, `library/core/README.md:29-30`).
- The default `HashMap` has a fixed seed: fast, but unsuitable for attacker-controlled keys; use `RandomState` in that case (`library/std/README.md:168`).

## What a library contract looks like

- `checked_add` has an `ensures`: it returns `Some` exactly when the sum fits. Its body is one `if other > !self` (`library/core/src/num/unsigned/arithmetic.rt:89`).
- `try_push`: either `Ok` and the new list equals the old list plus the value, or `Err(value)` and the list is unchanged (`library/third_party/rust/alloc/src/vec/editing.rt:15`).
- `swap`: `ensures Swaps` and `panics_only_if` an index is out of bounds (`library/third_party/rust/core/src/slice/edit.rt:13`).
- `split_at_mut`: the two parts are `take` and `drop` of the original, and the new whole equals the concatenation of the new parts (`library/core/src/slice.rt:148` for `requires`, :329 for panic).
- `#[total]` means no panic and termination; `#[never_panics]` means no panic only (`docs/GUIDE.md:90-97`).

Clause notation (`library/core/README.md:19-44`):

| Form | Meaning |
|---|---|
| `x.now` | what `&` points to |
| `x.old`, `x.new` | contents of `&mut` on entry and what the borrower receives back |
| `total_if`, `panics_only_if` | when a call definitely returns and when it may panic |
| `requires*`, `ensures*` | memory ownership taken and returned by a function |

Example from a library user (`library/alloc/README.md`, `library/arena/README.md`):

```rattle
let Ok(mut arena) = Arena::new_in(4096, Global) else { return };
let boxed = Box::try_new_in(1u8, &*arena);
drop(boxed);   // the block is not returned
arena.reset(); // everything is returned together
```

## Collections and formatting: surprises for Rust users

- `clone_from` clones the entire value and then discards the old one; it does not reuse the buffer (`library/core/README.md:148`).
- A clone is not required to equal the original: only a separate `is_clone` or `exact` relation says so (`library/core/README.md:147`).
- A contract sees only the elements in `Vec`, not capacity or allocator (`library/std/README.md:61`).
- `HashMap` iteration order is not promised; the contract sees a list of pairs whose order can change after any key change (`library/std/README.md:44`).
- `Backtrace` has no frames (`library/std/README.md:98`).
- `io::Error::new` stores only the text of the supplied error (`library/std/README.md:108`).

## Two allocators as examples

- `bump`: each thread allocates downward from its own 64 KiB chunk; `deallocate` is empty. This is 157 lines with `unsafe` inside and a contract on every function (`library/bump/src/lib.rt:23-150`).
- `arena`: one block from a parent allocator; `reset` and `drop` return everything together, even “lost” values. It does not grow. `allocate` is total, but no contract says when it succeeds (`library/arena/README.md:14-20`).
- `heap` is much more complex: a per-thread heap modeled on mimalloc, with freeing from another thread without waiting for the owner. No proof limits memory or time, and contracts do not rule out leaks (`library/heap/README.md`, `NOTICE:224-227`).

## Examples

| Directory under `examples/` | What it demonstrates (according to its README) |
|---|---|
| `chunks` | parallel work on slice chunks over `join`; safe code; termination is not proved |
| `exprc` | expression compiler to x86, proved against the processor model |
| `ray_tracer` | ray tracer against a mathematical specification, fast SIMD version |
| `rounding` | 17 `f32` functions with correct rounding for every argument (`sin`, `cos`, `tan` up to 6.5) |
| `zlib` | compression and decompression against a small reference decompressor of about 500 lines |

`skills/rattle/SKILL.md` is an agent guide: work order, how contracts see values, common errors, and where to copy from. Two useful rules: do not “pass” a check by weakening a contract (:24); after success, deliberately break the body and confirm that the build refuses (:222).

## What is proved, what is unsafe, and what is trusted

**Proved** (when building a verified program): no undefined behavior, the `main` contract holds, and a total program terminates (`docs/THREAT_MODEL.md:9-17`). Block rights rule out, among other things, use-after-free (`library/core/specs/Lemmas/Unsafe/Allocator/Safety.antt`).

**There is much `unsafe`.** A rough text count of `unsafe {` in `src`: `core` 301, `alloc` 146, `std` 746, `heap` 229, `os` 38, `arena` 19, `bump` 6. Safety comes not from the word `unsafe`, but from proved contracts. A type with raw memory writes `impl Owns`; a function uses `requires*` and `ensures*` (`library/core/README.md:8,32-37`).

**Not proved at all.** Unproved modules are listed in `BUILD.bazel`; a program that reaches them has no verdict:

- `core`: `mem`, `object`, `any::outline`, `slice::disjoint` (`library/core/BUILD.bazel:11`);
- `alloc`: `alloc`, `object`, `vec` (`library/alloc/BUILD.bazel:11`);
- `std`: `error`, `object`, `string`, `Rc` and `Arc` counters for `dyn` (`library/std/BUILD.bazel:12`).

Examples: `MaybeUninit::zeroed`, `assume_init_read`, `ManuallyDrop::take` (`library/core/README.md:109`).

**Safety proved, behavior not proved.**

- `docs/GUIDE.md:279`: apart from a few modules, everything is proved safe, but most of it still lacks functional contracts. The `core` README lists many contracts. Assumption: the guide is outdated or counts by method; this was not checked.
- `Once`, `OnceLock`, `Barrier`, and `mpsc` channels are “proved safe”, while who they admit and what they deliver are only tested (`library/std/README.md:136,146`).
- `Arc` counters have no contracts; contracts do not rule out leaks or unnecessary allocator failures (`library/std/README.md:54-65`).
- Linear-time text search is not proved (`library/core/README.md:203`).
- Even a verified program can run out of stack, heap, or threads; nothing is promised about time or memory (`docs/THREAT_MODEL.md`, guarantees section).

**Trusted.** The AnTT checker kernel (nobody has read it line by line), frontend (known silent wrong compilations), library contracts, x86 and Linux models, the `rattle` binary, and the build process (`docs/THREAT_MODEL.md:19-29`). Every foreign-function contract is an axiom (:45). The authors say a contract may mean less than it appears to mean (:56). A library that builds may still have a false contract; rely on the program verdict (`docs/THREAT_MODEL_DETAILS.md:266`).

## What Anu could adopt cheaply

These are proposals, not checked against Anu. The idea is described; Rattle code is not being ported.

1. **A pair of stopping and `try_` APIs in `lib/`.** `try_push` returns `false` and changes nothing; `push` stops the program. `Option` is not required; `bool` and `&mut` suffice.
2. **Checked arithmetic procedures.** `checked_add(a, b, &mut r) -> bool` can compare `b > MAX - a` before adding; likewise for `sub` and `mul`. An agent need not guess whether overflow stops it.
3. **An index-based arena over an array.** `[T; N]` plus `top`; return an index rather than a pointer; `reset` is one assignment. This is the `arena` idea without `unsafe` or language changes.
4. **A “what is not proved” section beside every `lib/` module**, and one line per procedure saying “stops when ...” (like `panics_only_if`).
5. **Contract-breakage tests** (`skills/rattle/SKILL.md:222`): for `dokaz.py` examples, keep a broken body that must be rejected. Examples should cover every result branch, including “nothing changed”.

## What was not read

- Most library bodies: selected parts of `bump`, `global`, the start of `arena`, `access`, `slot`, parts of `intrinsics`/`operations`, and several functions with their contracts.
- No files in `proofs/` and almost no files in `specs/` (only the beginning of `Safety.antt`); therefore “proved” claims came from READMEs and `THREAT_MODEL.md`, not from checking the proofs.
- `THREAT_MODEL_DETAILS.md`, `REFERENCE.md`, and `BY_HAND.md` were inspected only by searching for selected lines or not read.
- `library/*/tests` and `examples/*`: only the beginnings of example READMEs were read, not code.
- `skills/rattle/references/` and `skills/antt/` were not read.
- The heap README was not fully read for its consequences on code; the `heap` and `os` sources were not inspected.
- Third-party licenses were identified from names, the first lines of license files, and `NOTICE`, not from full license texts; selected source-file headers were checked.
