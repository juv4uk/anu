<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->
[Ukrainian version](03-backend.uk.md)

**Inspected code:** Rattle, Copyright 2026 Anthropic PBC, Apache-2.0, commit `964c98a009c6a0d360878e6400a96a7dd45be063`.

# 3. Rattle backend: from MIR to ELF

Paths below are relative to `rattle/compiler/`. The code was not built or run, and proofs were not checked: this report records what the code and its README files say.

## Scope: little code, many proofs

Line counts include blank lines and comments. The split is by directory name and is therefore approximate.

| Directory | `.rt` (code) | Of which tests | `.antt` (specifications and proofs) |
|---|---:|---:|---:|
| `backend` | 471,345 | about 89,000 | 1,850,719 |
| `base` | 4,331 | 377 | 5,573 |
| `encoding` | 3,603 | 289 | 5,727 |
| `pool` | 2,467 | 250 | 1,582 |
| `limits` | 1,239 | — | 129 |

In `backend`, there are nearly four `.antt` lines for every `.rt` line. The largest directories are `lemmas` (768k), `proofs` (437k), `refinement` (250k), `theory` (224k), and `specs` (153k). Thus “2.3 million lines of backend” means about 380k lines of code excluding tests.

## Map

| Directory in `backend/` | Contents |
|---|---|
| `build/` | input; assembles the stages |
| `passes/` | MIR passes |
| `codegen/` | three code generators: `baseline`, `quick`, `optimizing` |
| `x86/` | x86-64 instructions, bytes, assembler |
| `abi/` | type layouts, tables for generic code, foreign calls |
| `object/`, `link/`, `runtime/` | object files, linker, code present in every executable |
| `refinement/` | what it means for “machine code does what MIR says” |

Shared crates:

- `base` — common types: `ItemId` (a 64-bit hashed entity name, FNV; `base/src/item.rt:35,46`), `IdVec`, `Name`, `Span`, `SmallVec`.
- `encoding` — a custom binary format for everything the compiler writes for itself: trait `Encode` with a reference decoder in the proof (`encoding/src/lib.rt:64`), and an 8-byte checksum at the end (`encoding/src/file.rt:127`).
- `pool` — a fixed thread pool, with `pool.map` as parallel `map` (`pool/src/lib.rt:151`).
- `limits` — all bounds in one place, for example `MAX_OFFSET = i32::MAX` (`limits/src/lib.rt:79`).

## Stages

```text
MIR
 -> passes (prune, statics, atomics, recursion)
 -> optimization / specialization
 -> x86-64 code generation (quick | optimizing; baseline fallback)
 -> object -> link -> ELF
 -> comparison: is this code for exactly the MIR that was proved?
```

The entry point is `build` (`backend/build/src/lib.rt:90`). `Program` carries crate MIR, hints (which must not be trusted), assembler function code, `main`, and limits (:50). `Config` selects stages (`backend/build/src/config.rt:22`):

| Mode | MIR -> MIR | MIR -> x86-64 |
|---|---|---|
| dev (default) | one pass of `passes/quick-specialize` | `codegen/quick` |
| O3 | `passes/optimize` in rounds plus small passes | `codegen/optimizing` |
| baseline | prune only | `codegen/baseline` |

Optimization must not break the build. After a failure, `build` retries without one feature at a time (`Config::give_up`, `config.rt:185`): library optimization, copies, flat atomics, rewrites, down to a clean baseline. Each fallback attempt is recorded in `Built.retries`; functions on which a pass gave up are recorded in `Built.fallbacks`.

## MIR passes

- **prune** removes code unreachable from `main` and statics; first it clears methods nobody selects and bytes of unnamed statics.
- **recursion** (O3 only) turns tail self-calls into loops, including cases where the result is added, multiplied, or exponentiated (the accumulator is stored in a variable).
- **statics** turns reads from immutable statics into values.
- **atomics** (O3) turns atomics into ordinary loads/stores if no thread is started anywhere in the whole program.

### `passes/optimize` (O3)

A sequential step plans which instances of generic functions to create; functions are then optimized in parallel in waves, after those they may inline. Passes are `specialize`, `resolve`, `separate`, `inline`, `propagate`, `sweep`, `pick`, `promote`, `split`, and `control`; the last six repeat for several rounds. `devirtualize` makes a call direct when inlining reveals a table.

The README is explicit: independence of the result from thread count is **not proved**, and different (but correct) builds of the same code have occurred.

### `passes/quick-specialize` (dev)

It reads MIR into flat instructions, then in one pass substitutes type arguments, inlines small functions, and folds constants. How much to copy is bounded by **fuel**: a function may spend N times its own size. Fuel and policy are not trusted; a bad choice produces slow code, not incorrect code.

## Code generators

All three share one ABI, one linker, and one theorem, so their code can be mixed. Dispatcher `compile_function` (`backend/codegen/src/code.rt:24`) tries the better generator first and uses baseline if it refuses.

A better generator is admitted only through trait `ProvedBackend` (`backend/codegen/src/code/optimize.rt:16`): its `compile_proved` must promise `IsOptimized` in its contract. `NoBackend` (:37) always refuses.

### baseline

`compile` (`backend/codegen/baseline/src/function.rt:47`): one pass; every value lives in the stack frame; a generic function has one copy and reads a table. In proved builds, `PROVED_ONLY = true` (`codegen/src/define.rt:27`): anything not covered by proof returns `Unproved` instead of code.

### quick

`Backend::compile` (`backend/codegen/quick/src/lib.rt:92`); `None` means “leave it to baseline”. Seven steps: read into flat word operations with folding; promote objects whose addresses do not escape into variables and unroll short loops; recall and decide (repeated reads and redundant branches); thread (skip known checks, conditional moves, binary search for long `match`); backward pass (liveness, dead code); forward pass (registers); emit (instruction selection and encoding).

It refuses values larger than 1 MiB and frames larger than 2 MiB, among other cases.

### optimizing (O3)

`compile` (`backend/codegen/optimizing/src/lib.rt:47`): `to_mid::lower` converts MIR to the Mid graph; `o3_pipeline::optimize` (`pipeline/src/lib.rt:50`) runs passes and emission. There are two intermediate languages: **Mid** and **Low** (`ir/mid`, `ir/low`).

Passes (`passes/src/lib.rt:43`): `simplify` (value numbering, ranges, loop versions, superwords), `loops`, `vector` (loop vectorization), `columns`, `expand`, instruction selection, `alloc` (registers), `tails`/`share`, `check_alloc`, `order`. If an optional step fails its checks, `run` tries simpler code (for example, without vectorization).

The main idea: **the search is not trusted**. Most passes search for something (such as register allocation); a proved checker accepts or rejects the result.

## Bytes, objects, and linking

- Encoding: `encode` for `Inst` (`backend/x86/encode/src/lib.rt:59`) and the assembler with labels (`x86/assembler/src/encode.rt:20`, `assembler.rt:110`).
- `object`: `Code` contains bytes and relocations (`object/src/code.rt:17`), `Symbol` (`object/src/symbol.rt:17`), `Definition`, and `Object` (`object/src/item.rt:165,241`).
- `link` (`backend/link/src/lib.rt:72`) produces static position-independent ELF. It is parallel; only size accumulation is sequential. The contract says success exactly when `CanLink`, result is `IsStaticPie`, and the loaded file contains a program. It inserts stubs at 2 GiB. There are three segments: read; read+execute; read+write (`link/src/elf.rt`, table near the beginning).
- Generic-code tables are built by a small runtime from “recipes” on first use. It is not written in Rattle; it uses a small custom language because it runs where MIR cannot take steps.

### Final comparison

`executable_for` (`backend/codegen/src/compare.rt:47`; for dev, `build/specializing/src/verdict.rt:37`) does not compile anything. It checks whether the linked file contains code for each entity in the proved crates and whether the crates meet the assumptions under which the code was produced. Hints, plans, and object files therefore need not be trusted. A proved dev build uses `compile_crate`, `compile_rest` (`build/specializing/src/part.rt:142,183`), `link_parts` (`linked.rt:120`), and ends with this comparison.

## What is proved

There are three levels of claims:

1. **Function.** `IsCompiledFrom` / `IsCompiled` (`backend/codegen/common/interface/specs/Compiled.antt:168,186`): if a generator emits code, that code behaves like MIR until MIR aborts. Refusal is always allowed.
2. **Executable.** `IsCompiledFrom` (`backend/refinement/linux/specs/Executable.antt:370`): every fair execution of the file corresponds to an execution of MIR — same system calls, order, and termination. A process killed by a signal is a separate exception.
3. **Build.** `IsBuiltFrom` (`backend/codegen/specs/Program.antt:78`): properties proved about MIR (`IsVerified`) hold for the file's bytes; if MIR does not abort, the file does only what MIR permits.

Passes have theorems of the same kind: a copy is allowed if the original is safe (`pruning_composes`, `optimizing_composes`, `making_plain_composes`).

### What the theorem does NOT say

- That the compiler will produce anything: it may refuse, run out of memory, or fail to terminate. This is only tested.
- That optimization is faster. “Change nothing” satisfies every contract, so tests set minimum thresholds for required rewrites.
- Anything about the stack: overflow is allowed on any call. A program that overflows immediately satisfies the theorem.
- Anything about time, side channels, or file contents on disk.
- Anything about unproved builds: `--unproved`, `proved = False`, `rattle object`, or `-O3` on one crate. Programs with foreign code are not covered by the executable theorem.

## Trusted assumptions

According to `backend/refinement/README.md`, `DETAILS.md`, and `docs/THREAT_MODEL.md`:

- the AnTT kernel and elaborator that check proofs (the docs say nobody has read the kernel line by line);
- the x86-64 and Linux model: its Lean version is tested, while equality with the AnTT version is assumed; it is known to omit rare executions;
- an x86-64-v3 processor and behavior like Linux 6.18; the vDSO `clock_gettime` code is not proved;
- the environment: file descriptors 0-2 are open, seccomp does not block required calls, the program does not open `/proc/self/mem`, and only certain signals arrive;
- one reasoning step about new memory (model condition L20) has not been checked by machine;
- the theorem statements themselves and MIR semantics;
- the frontend: silent compilation errors are known, and proofs concern MIR, not source text;
- the `rattle` executable itself is **not verified** (backend sources are proved), together with bootstrap, Bazel, and SHA-256.

A text search for `axiom` and `sorry` in the `.antt` files of these five directories found nothing; this is not a substitute for printing axioms during checking.

## What Anu could adopt cheaply

1. **Tests that show a checker really checks something.** Rattle notes that an empty transformation satisfies a contract, so it has thresholds. For `../../tools/dokaz.py`, keep examples with intentionally false promises that must be rejected, and flag a program with no `assert!` as one where nothing was proved.
2. **Do not trust search; check its result.** If Anu ever gains code generation or rewriting, keep the clever part untrusted and let a small checker compare output with input.
3. **Refuse instead of guessing, with a named reason.** Like the baseline `Refusal` table: a list of “what is rejected and when”. Anu already gives suggestions; adding a complete list of implementation limits beside them would be cheap.
4. **An honest statement about stack.** A proved Rattle program can still overflow. Anu's report about `../../tools/dokaz.py` could say this too (assumption: `../../docs/reference/language.uk.md` was not read; it may already say so).
5. **Fallback in stages.** If `anu.py` gets optimization modes, retry without optimization after refusal and print exactly what was disabled.

## What was not read

- Proofs (`proofs`, `lemmas`, `theory`): none were read; only a few `.antt` specifications were inspected.
- The bodies of optimize, quick-specialize, simplify, vector, alloc, and all three code generators: READMEs and contract signatures were read, not algorithms.
- `x86/` (encoding tables), `abi/` (layouts, FFI), `runtime/`, `bodies/`, `fallback/`, `hooks/`, `profile/`, `object/`: only type names or READMEs.
- `base`, `encoding`, `pool`, `limits`: file headers and selected functions.
- The x86 model (`x86-model/`), `THREAT_MODEL_DETAILS.md`, and codegen common interface specifications other than two entries.
- Performance and test-coverage numbers were not measured.
