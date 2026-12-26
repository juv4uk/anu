<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->
[Ukrainian version](02-pipeline.uk.md)

**Inspected code:** Rattle, Copyright 2026 Anthropic PBC, Apache-2.0, commit `964c98a009c6a0d360878e6400a96a7dd45be063`.

# 2. The Rattle compiler pipeline: from CLI to MIR and beyond

Paths below are relative to `rattle/compiler/` unless noted. This is a source-reading report; nothing was built or run.

## 2.1. At a glance

```text
rattle STEP ...                       cli/rattle/src/main.rt:59
  -> Arguments::parse                 cli/src/arguments.rt:238
  -> Session (one crate)              driver/src/session.rt:42
       load: files and modules        driver/src/modules.rt:338
       resolve + constants           driver/src/scope.rt:122
       check: batches of items        driver/src/outputs.rt:251
         types        (typeck)        driver/src/passes/typing.rt:24
         elaborate -> typed body     elaborate/src/lib.rt:176
         borrowck                    driver/src/passes/borrows.rt:26
         lower -> MIR                driver/src/passes/lowering.rt:57
  -> MIR: write to file, interpret, send to backend, or prove
```

`syntax`, `resolve`, `typeck`, `traits`, `types`, `known`, `backend`, and `proving` are outside this chapter.

Approximate source sizes, counting `.rt` lines together with tests: cli 10.7k, driver 25.8k, elaborate 36.7k, lower 14.5k, mir 4.7k, borrowck 30.5k, body 7.6k, interpreter 13.5k, engine 2.3k.

## 2.2. `cli`: commands

Four programs share one library (`cli/src/lib.rt:4`):

- `cli/rattle/` — the full command: compile, optimize, prove, and interpret;
- `cli/bootstrap/` — compilation steps only, without the optimizer or AnTT (`cli/bootstrap/src/main.rt:4`);
- `cli/verified/` — a compiler filter without external code, with its own specification;
- `cli/listing/` — used to recheck a verdict.

The rule is one invocation, one step, one crate; Bazel schedules the steps. `build` is the exception.

Steps (`Step`, `cli/src/arguments.rt:152`): `build`, `interface`, `codegen-interface`, `shims`, `mir`, `bodies`, `export`, `object`, `imports`, `link`, `interpret`, `expand`, `logic`, `contracts`, `theorem`, `typing`, `verdict`, `test-list`. Dispatch is one `match` in `cli/rattle/src/main.rt:95`.

Useful details:

- `main` runs the work in a separate thread with a larger stack (`cli/rattle/src/main.rt:45`);
- only `build` is parallel by default; other steps use one thread;
- files exchanged between steps include interfaces, layouts (codegen interface), MIR, bodies, and objects; the header rejects a file from another compiler (`cli/src/header.rt:4`);
- opening a crate for any step uses one `load` function (`cli/src/steps.rt:408`): it reads dependency interfaces, creates a `Session`, and loads files;
- the `mir` step calls `session.check` and writes all batches as one `Unit` (`cli/src/steps.rt:121`).

## 2.3. Modes: with and without proofs

### Without proofs

- `build NAME=ROOT[,DEPENDENCY]...` compiles and links everything in one process. “It checks no proof, so it gives no verdict” (`cli/rattle/src/build.rt:4`). It prints a reminder at the end (`build.rt:167`).
- An executable without a verdict requires `--unproved`, for both `build` and `link` (`cli/src/arguments.rt:648,661`). The flag is an error on other steps.
- `build` does not accept `--spec`, `--antt`, `--contracts`, `--tests`, or other proof options (`arguments.rt:374`).
- `--incremental` and `--watch` exist only for `build`.

Optimization levels (`cli/rattle/src/config.rt`, branches in `build.rt:88-99`):

| Level | Behavior |
|---|---|
| dev (default) | specializes generic code (bounded by `--fuel`), inlines small functions, allocates registers |
| `-O3` | all passes; with `--whole-program`, all crates together; supports `--profile` |
| `--baseline` | no optimizations; used for bootstrapping and compiler tests |

### With proofs

Step order (`cli/rattle/src/proofs.rt`, `bazel/proofs.bzl`):

1. `logic` checks the logic directory (`proofs.rt:39`);
2. `contracts` checks the crate's `specs/` (`proofs.rt:77`);
3. `theorem` checks `proofs/` and writes a theorem together with MIR (`proofs.rt:315`);
4. `typing` checks MIR theorem types; if skipped, the verdict does it (`proofs.rt:466`);
5. `verdict` links crate theorems and compiles the proved MIR itself (`proofs.rt:513`, `cli/rattle/src/proved.rt:31`).

`theorem --trial` reports what was not proved and writes no theorem. `--only PREFIX` proves only the named functions and their dependencies (see `arguments.rt` help).

`verdict --mir` writes MIR instead of an executable, for `verified compile`. Programs with external code can receive a conditional verdict: contracts of foreign functions become axioms and are printed (`proofs.rt:582`).

### `verified`: compiler with a claim

```text
verified mir NAME=ROOT[,DEPENDENCY]... < sources.tar | verified compile --unproved > program
```

The steps are deliberately separate: “so that the MIR is in the claim. Nothing else says what the source means” (`cli/verified/src/main.rt`). `mir` has no specification (`front.rt:4`); `compile` has an `ensures ... Compiles` contract (`back.rt:18`). Input is a ustar archive parsed by the program itself (`front.rt`, `unpack`).

### Trusted components

`rattle/docs/THREAT_MODEL.md`: proofs concern MIR, so the frontend (source to MIR) is trusted. The borrow checker and proof generator are not trusted because AnTT checks their output. Without proofs, even safe code can corrupt memory according to the same document. `THREAT_MODEL_DETAILS.md:285` lists known frontend bugs.

## 2.4. `driver`: one crate as a set of queries

`Session` holds the crate source and everything computed from it (`driver/src/lib.rt:4`). Main outputs (`driver/src/outputs.rt`): `interface` (:49), `check_declarations` (:148), `check` (:161), `object` (:193); bodies for the optimizer are in `driver/src/bodies.rt:26`.

**Layers.** Each output builds keys layer by layer and stops at the first layer with errors, because later passes assume there are no errors (`outputs.rt:6`).

**Keys** (`driver/src/query.rt:37`): `Batch` (input), `Text`, `Mir`, `Mentions`, `Code` for a batch; `Layout`, `Header` for one item; shared `Imported`, `Generators`, `Owners`, `MadeUp`.

**Batches** contain several items from one file because each query has a fixed cost and items are short (`driver/src/batch.rt:4`). A batch is named after its first item.

**Constants are resolved in rounds.** A header such as `[u8; SIZE]` needs a value, while a body is checked only after all headers. Therefore a placeholder is placed in the header, and a body that needs it fails until the next round (`driver/src/constants.rt`, introductory comment).

**The interpreter computes constant values** on the same MIR: the required item is lowered on demand, outside the engine (`driver/src/evaluate.rt:4`, `Run` at :127).

### One item through the pipeline

1. `lower_batches` moves several items through stages so a pass fits in the processor cache (`driver/src/passes/stages.rt:4,125`). Everything order-dependent is in the final stage.
2. `check_body` (`driver/src/passes.rt:327`) checks body types and repeats until const arguments and open `dyn` types are known.
3. `check_text` (`passes/typing.rt:24`) parses the body and calls `typeck::check`.
4. `elaborate_checked` (`passes.rt:422`) turns the typed tree into typed bodies.
5. `check_borrows` (`passes/borrows.rt:26`) first performs admission (`known`, checking that the body is valid), then `borrowck`.
6. `lower_code` (`passes/lowering.rt:57`) calls `lower` and produces MIR.

Dependencies of the form “a body needs a number, the number needs another item” are handled not by recursion but by an explicit task machine, `Task` (`passes/demands.rt:4,60`).

Two cases are fixed by **retrying after failure** (`demands.rt:256`): an unexpanded macro in a body is expanded and checked again; a borrow error that can be fixed by promoting a value to static storage enables promotion and retries (`next_promotion`; similarly in `checked_bodies`, `passes.rt`).

## 2.5. `engine`: incrementality

A small general query engine (2.3k lines) (`engine/src/lib.rt`):

- `Engine::set` sets input; `build` completes goals (`engine/src/engine.rt:64,127`);
- a query reads only through `Reader`, which records what it reads (`reader.rt:54`);
- **a query never waits**: if it sees an unready key, it returns `Pending` and is run again later. Queries therefore do not nest on the stack and need no locks;
- building happens in waves: all ready slots are tried in parallel, then results are recorded (`wave.rt:56,170`);
- red-green reuse: if inputs read have not changed, a query does not run; if it runs and returns the same value, that is not a change (`update.rt:53,94,119`);
- `OneShot` mode records no reads; `Incremental` does (`memo.rt:14`);
- dependency cycles are searched only when a goal is stuck (`cycle.rt:48`).

The authors explicitly say that correspondence with a clean build is proved, while the amount of repeated work, absence of hangs, and cycle behavior are only tested (`engine/src/lib.rt`). Separately, `driver/src/scope.rt:4` has a TODO: that name updates miss nothing is only tested.

## 2.6. `elaborate`: typed tree to typed bodies

This is the largest directory. Its design (`elaborate/src/lib.rt:4`): one traversal writes a **draft** with temporary variables, pattern checks, and a release for every variable at every scope exit. Later, analysis of how the draft uses each place determines closure captures, which parts are destroyed, and where each variable lives.

- `elaborate` (`elaborate/src/lib.rt:176`) -> `write_all` (:202) -> `Walk::function` (`walk/functions.rt:59`) -> `add_bodies` (:250) -> `Emitter::emit` (`emit.rt:137`).
- Result `Elaborated` (`lib.rt:75`): bodies, new items (closure types and impls), strings, and `prove!` clauses. One function can produce several bodies: itself, closures, `async` blocks, and promoted statics.
- Constants and statics become parameterless functions.
- `derive` (`lib.rt:288`) writes methods nobody wrote (`Clone`, `Default`, comparisons, `Hash`, and `drop`).

Subdirectories: `walk/` (expressions, `match`, calls; work uses the heap to avoid stack overflow, `walk/tasks.rt`), `draft/` (scopes and exits), `drops/` (whether each released part is complete; refuses to lose a linear structure), `frame/` (what a future stores across `await`), `exhaustive/`, `decisions.rt` (branch selection through nested `switch`), `closures/`, `derived/`, `context/`, `writer/`, `emit/`.

## 2.7. `body`: language between passes

A typed body is what `elaborate` gives to borrow checking, the proof generator, and `lower` (`body/src/lib.rt`).

- All statements are in one array; references are small numeric descriptors inside a function.
- `Statement` (`body/src/statement.rt`): `Assign`, `Call`, `Write`, `Unpack`, `Replace`, `Drop`, `Scope`, `Branch`, `Switch`, `Block`, `Loop`, `Exit(n)`, `Return`, `Unreachable`, `Await`, `Note`.
- `Operand` = `Copy` | `Move` | `Constant`; `Callee` can be a function, witness method, `dyn` method, or indirect call.
- `Note` is a non-runtime step needed by borrow checking and proofs (`Mention`, `Ends`, `Freeze`, `Reserve`, ...).
- `Home` (`function.rt:23`): a variable in a local slot (without an address), on the stack, or in a coroutine frame.
- `Writer` writes a body top-down (`writer.rt:52`); `Ranged` (`ranged.rt:42`) is a body whose descriptors have already been checked, so later passes need no bounds checks.

Control flow is structured: only nested bodies and `Exit(n)`, without a basic-block graph or `goto`.

## 2.8. `borrowck`

Moves, mutability, borrows, and lifetimes are analyzed one function at a time (`borrowck/src/lib.rt`, `borrowck/README.md`). It changes nothing.

- `Scratch` (`lib.rt:89`) holds three analyzers — `walk`, `moves`, `loans` — and reuses memory. Entry points are `check` (:134) or `check_admitted` (:169).
- For each body, starting with the deepest closures (`check_all`, :223): `Moves::run`, then `analyze` (:282), which traverses facts, promises, projections, and loans.
- **Moves** use one traversal; each place in a scope has one byte of flags: unassigned, complete, moved, unpacked, pinned (`moves.rt:40`). A loop repeats only if its head learns something new. The precise move site is found with a second traversal only for the error message (`moves/blame.rt`).
- **Loans:** first, each is checked as though all threads could act at every step (fast); only a failed case is analyzed along paths (README, item 1).
- A closure passes its requirements up to the function that created it (`closures.rt`).
- If errors exist, the whole body is checked again in a softer `unheld` mode (`check_tested` in `lib.rt`): the strict rule required by proofs is tried first.
- `solve_item` (`lib.rt:67`) gives found lifetimes to the proof generator.
- The README lists separately where borrow checking is strict and where it is more permissive than usual.

## 2.9. `lower` and `mir`

`lower` converts typed bodies and items into MIR and, according to its code, is proved against `compiler/body/specs` (`lower/src/lib.rt`). It accepts only crates admitted by `known`.

- Entry points (`lower/src/entries.rt`): `function` (:38), `coroutine` (:62), `static_item` (:125), `item` (:163), `built_ins` (:290). The result is `Lowered`: functions and declarations (`context.rt:52`).
- Separate parts: `emitter/` (statements, places, drop flags, coroutine frame), `erasure*` (source types to MIR terms), `openings*` (`dyn`), `upcasts.rt`, `statics.rt` (a static must consist of literals and constructors without control flow).
- When a constant must be computed, `Pending::lower` first tries to fold it statically; otherwise it gives the function to the interpreter (`driver/src/evaluate.rt`).

`mir` is the MIR storage representation (`mir/src/lib.rt`): an item is one byte string, making copying, comparison, and storage cheap; passes see only ordinary enums.

- `Function` (`mir/src/item.rt:30`): generics, parameters, result, variables (parameters first), entry point, body.
- `Statement` (`mir/src/body.rt:45`): `Assign`, `Store`, `Call`, `Cond`, `Switch`, `Block`, `Loop`, `Exit`, `Return`, `Abort`, `WithStorage`, `WithWitness`, and others. Control flow is structured again.
- `Operand` (`rvalue.rt:16`) is only `Copy` or a constant. `Place` (:53) contains a pointer, type, and projections. `Rvalue` (:77) covers arithmetic, specific casts (`TruncatingCast`, `SaturatingCast`, ...), `Load`, and `AddressOf`.
- `AbortKind` covers program refusal and stack, heap, type, and table overflows.

## 2.10. `interpreter`

The MIR interpreter is described as “to be read beside `logic/semantics`” (`interpreter/src/lib.rt`). It has two roles: the `interpret` step and constant evaluation.

- `Program` gathers MIR from all crates; `run` executes from `main` (`program.rt:25,80`), and `compute` evaluates a static value (:86).
- `Options` (`run.rt:16`): `seed` determines all choices, making runs reproducible; it also sets allowed system calls and the step limit.
- Memory consists of blocks with pointer provenance (`machine/memory.rt`); threads, atomics, and data races are modeled (`machine/history.rt`).
- A fault (`Fault`) is printed with a stack: thread, function, and statement path.
- The `interpret` step requires `main` to take no parameters and return `u8` (`cli/rattle/src/interpret.rt`, `can_be_main`).

## 2.11. After MIR

- `bodies`/`export`/`object` produce MIR for the optimizer and an optimized object. Such an object is “no theorem covers” and is accepted only by `link` (`cli/rattle/src/bodies.rt:4`).
- `build` sends objects or bodies to the backend (`cli/rattle/src/build.rt:88`).
- `theorem` turns MIR into proof obligations (the `prover` crate, not read).
- `verdict` takes MIR from theorem files and builds an executable from it through `backend::build` (`proved.rt:147`).

## 2.12. What Anu could adopt cheaply

These are proposals, not verified changes. Anu has no compiler of its own, so they concern the checker and scripts.

1. **Check in layers and stop at the first layer with errors** (`driver/src/outputs.rt:6`). The agent receives no cascading errors. Assumption: `../../tools/core_check.py` can be organized this way; its code was not read for this chapter.
2. **State in the run itself whether anything was proved.** Rattle does not produce an executable without a verdict unless `--unproved` is supplied, and prints a reminder. For `anu.py`, one “not proved” line after a normal run may be enough.
3. **A quick proof attempt.** `theorem --trial --only NAME` shows what remains unproved without a full theorem. Assumption: `../../tools/dokaz.py` could use it; how that script launches Rattle was not checked.
4. **A MIR interpreter as another witness for `../../tools/fuzz.py`.** The `interpret` step is reproducible with `--seed` and identifies the fault location. Anu's `main` would need a form accepted by `can_be_main`. Assumption: this is cheaper than full compilation; not measured.
5. **Structured control flow with `Exit(n)` as the only intermediate representation.** If Anu ever lowers code itself, this may be the simplest option without a block graph: `while`, `if`, and `return` map directly.

## 2.13. What was not read

No `.antt` specifications or proofs and no tests were read. Statements about what is proved paraphrase code comments and documentation. Nothing was run.

Read in full or nearly in full (some `ghost`/`requires`/`ensures` lines were skipped):

- cli: `rattle/src/main.rt`, `rattle/src/interpret.rt`, `rattle/src/config.rt`, `src/lib.rt`, `verified/src/{main,front,back,options}.rt`, `bootstrap/src/main.rt`;
- driver: `lib.rt`, `front.rt`, `passes.rt`, `passes/{bodies,typing}.rt`;
- engine: `lib.rt`, `engine.rt`, `entries.rt`, `update.rt`, `wave.rt`, `cycle.rt`, `memo.rt`;
- `elaborate/src/lib.rt`, `body/src/{lib,statement}.rt`, `mir/src/{lib,body,rvalue,item}.rt`, `lower/src/{lib,context}.rt`, `borrowck/src/lib.rt`, `borrowck/README.md`, `interpreter/src/{lib,run,program}.rt`.

Read in part: `cli/src/{arguments,steps}.rt`; `cli/rattle/src/{proofs,build,bodies}.rt` and the beginnings of `build/{round,schedule}.rt`; `driver/src/{session,query,outputs,batch,evaluate,constants,scope}.rt`; `driver/src/passes/{demands,stages,borrows,lowering}.rt`; `engine/src/reader.rt`; `body/src/function.rt`; `lower/src/entries.rt`; `borrowck/src/moves.rt`; the beginning of `THREAT_MODEL.md`; excerpts from `bazel/{proofs,rules}.bzl`.

Only file lists and introductory comments were inspected (not code) in the rest of `elaborate/`, `lower/`, `borrowck/`, `body/`, `interpreter/`, and `driver/` (including `back/`, `callees`, `codegen_interface`, `imports`, `macros`, `modules`, and `testing`).

Not opened: `cli/listing` (except the beginning of `main.rt`), `cli/header`, most of `cli/rattle/src/build/`, `sources.rt`, `inputs.rt`, `hosted.rt`, `testing.rt`; `engine/src/{queries,rules,schedule,store,interner,boxed,key}.rt`.
