<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->
[Ukrainian version](04-proofs-and-trust.uk.md)

**Inspected code:** Rattle, Copyright 2026 Anthropic PBC, Apache-2.0, commit `964c98a009c6a0d360878e6400a96a7dd45be063`.

# 4. Proofs and the trust model

Paths below are relative to the Rattle repository root. This chapter is based on source and documentation reading; nothing was built or run. Numbers about checks and bugs are reported by Rattle's own documentation and were not independently verified here.

## 4.1. Summary

- A proof is about MIR (compiler intermediate code), not source text. Nothing is proved from source text to MIR (`rattle/docs/THREAT_MODEL_DETAILS.md:7`).
- AnTT, a separate proof assistant in `antt/`, checks proofs. The proof generator and borrow checker are not in the trusted computing base (`rattle/docs/THREAT_MODEL.md:29`).
- The trusted components include AnTT, the compiler frontend, definitions, x86 and Linux models, the driver, the `rattle` binary, and the build (`rattle/docs/THREAT_MODEL.md:19-27`).
- A person must read contracts and `specs/` themselves: a proof does not catch a false or weak specification (`rattle/docs/THREAT_MODEL.md:5`).

## 4.2. Where things live

| Directory | Role |
|---|---|
| `rattle/compiler/proving/statements` | reads function clauses and assembles proof obligations |
| `rattle/compiler/proving/descriptions` | describes functions, types, and crates as flat data |
| `rattle/compiler/proving/validation` | proves that a statement matches its description; AnTT checks it |
| `rattle/compiler/proving/derivation` | selects typing rules from borrow-checker output |
| `rattle/compiler/proving/proof-terms` | turns rules into goals and function proofs |
| `rattle/compiler/proving/prover` | orchestrates the process: crate theorem, linking, verdict |
| `rattle/compiler/antt` | compiler-side interface to AnTT (written in Rattle) |
| `rattle/compiler/antt-facade` | Rust layer that actually calls AnTT |
| `rattle/compiler/known` | validates data after expansion so later passes cannot fail |
| `rattle/compiler/lemmas` | shared definitions and lemmas for compiler proofs |
| `rattle/logic` | MIR semantics, program logic, theorem statements (`.antt`) |
| `rattle/bootstrap` | first self-hosting step: a small proved backend |
| `antt/` | AnTT: parser, elaborator, tactics, two kernels, `antt-core` |
| `x86-model/` | formal x86-64 and Linux process model (Lean and AnTT) |

## 4.3. From `requires`/`ensures` to obligations

### One contract is one predicate

A function contract is one `spec`, an arbitrary predicate over its execution; the other clauses are shorthand for it (`rattle/compiler/proving/statements/README.md:3`). The expansion table is at `statements/README.md:119-124`:

| Written form | Meaning |
|---|---|
| nothing | `partial any_effects ⊤ run ⊤` |
| `requires { P }`, `ensures { Q }` | `partial any_effects P run Q` |
| plus `panics_only_if { K }` | panic is allowed only under `K` |
| plus `total_if { T }` | also terminates when `T` |
| `#[total]` | does not panic and terminates |

- `partial` means safe and, if it returns, the postcondition holds; `total` also means it terminates (`statements/README.md:13`).
- The condition language is AnTT, not Rust: `-` saturates at 0 and division by 0 yields 0 (`rattle/docs/THREAT_MODEL_DETAILS.md`, “Contracts that mislead”).
- Clauses are read in `rattle/compiler/proving/statements/src/clauses.rt` (special forms at :17, four simple clause forms at :375).

### Goals

1. `derivation` converts borrow-checker state into a list of typing rules. The list does not mention values or clauses (`rattle/compiler/proving/derivation/README.md:7`).
2. `proof-terms` turns it into `NAME-needs` (what the author must prove), `NAME-given` (invariants and loop measures), and `NAME-lemma` (the function theorem) (`proof-terms/README.md:12`).
3. A lemma has two halves: `logic/checker` accepts the derived computation tree by evaluating it, thereby discharging ownership questions; value goals remain (`proof-terms/README.md:22`).
4. The checker in `logic/checker` is proved once. Its types are numbers, and MIR steps must evaluate to exactly the function's MIR, so it does not parse MIR or trust the generator (`rattle/logic/checker/README.md:3-10`).

Sources of goals:

- each integer operation or `as` cast creates an overflow, division-by-zero, or fit goal; an index creates a bounds goal (`derivation/README.md:44`);
- a call creates the callee's `requires` goal, and its `ensures` becomes a fact for the rest of the body (`derivation/README.md`, “What a goal knows”);
- a loop in a `#[total]` function requires an invariant and a decreasing measure;
- at the end, a `returns-...` goal is created for each `ensures`.

A proof sees only the contracts of called functions, never their bodies; a separate theorem composes crates (`rattle/logic/README.md:39`). A goal names only what its body mentions, so unrelated changes do not affect its proof (`rattle/logic/statements/README.md:7`).

### Who answers goals

- No tactic runs unless `proofs/` requests it (`derivation/README.md:61`). Usually this is one `default_tactic` line in `proofs/Lib.antt`; otherwise an answer is written for each goal or a function is proved manually (`rattle/docs/BY_HAND.md`).
- The proof author is treated as an adversary: they may be mistaken or seek a bypass. Therefore a proof cannot have holes, declare or use axioms not recorded in the build, and specifications cannot refer to `proofs/` (`rattle/docs/THREAT_MODEL_DETAILS.md:91`).
- `prove!` is only a hint to the generator; it is not part of any theorem (`THREAT_MODEL_DETAILS.md`, “What isn't claimed”).

## 4.4. Who checks the proof

### Call path

`prover` assembles an AnTT project, calls it through `rattle/compiler/antt/src/facade.rt` (:389 `check_whole`, :472 `check`), and `rattle/compiler/antt-facade/src/check.rs:101` passes it to AnTT libraries. AnTT can abort the process; compiler contracts deliberately represent this with the opaque `AnttMayPanic` (`rattle/compiler/antt/src/lib.rt:16`, `compiler/antt/specs/Panics.antt:8`).

### Inside AnTT

- The elaborator and tactics produce terms; a separate small kernel without metavariables checks every term (`antt/docs/overview.md:11`).
- There are two kernel implementations: fast `antt/kernels/judge` (it produces the verdict for `antt check`) and slow `antt/kernels/proved` (used by `antt-core` to check completed files) (`overview.md:12`).
- The slow kernel is claimed to have a Lean theorem: what it accepts without axioms does not prove falsehood. The proof is not published and does not cover the code around the rules (`antt/README.md:69`, `antt/docs/overview.md:64`).
- “This text means this term” depends on the elaborator; there is no second checker for this (`overview.md:53`).
- According to the docs, both kernels are only a few days old; no human has read the fast kernel line by line (`overview.md:62`).
- AnTT counts its own bugs: since August 31, on the main branch, 31 cases where false statements were checked, 8 still open (`overview.md:79`). The weakest area is the cache (`rattle/docs/THREAT_MODEL.md:53`).
- For an important verdict, the docs recommend an empty cache directory (`ANTT_CACHE_DIR`) or `--no-cache`, followed by another `antt-core` check (`antt/README.md:69`, `overview.md:58,64`).

## 4.5. What is actually proved

The program theorem is `IsVerified` (`rattle/logic/guarantees/src/Verified.antt:50-58`):

- `typed`: crates pass MIR type checking (without this, broken MIR could “satisfy” any `ensures`; `Verified.antt:54`);
- `correct`: the linked program satisfies the `main` claim for all inputs.

It relies only on MIR semantics. An error in the logic or a foreign contract may prevent a proof, but cannot make the theorem false if `main` does not depend on it (`rattle/logic/guarantees/README.md:3`). The verdict is assembled in `rattle/compiler/proving/prover/src/verdict.rt:295`.

Other contracts are crate theorems, stated in the logic (`rattle/logic/README.md`, “What to read”).

The compiler accepts only the logic text it was built with: library hashes are embedded in it (`rattle/logic/README.md:76`, `rattle/compiler/proving/logic-hashes/quote.sh`).

What `IsVerified` does not promise:

- that the program does anything: stack or memory exhaustion satisfies any contract (`THREAT_MODEL_DETAILS.md:27`); stack requirements cannot be expressed (:21);
- anything about time, memory, side channels, or file contents;
- anything final for a library: it can build with a false contract because some checks happen only for the whole program (`rattle/docs/THREAT_MODEL.md`, “Unlinked libraries”).

## 4.6. Trusted computing base

| Component | A bug there could mean |
|---|---|
| AnTT: kernel, elaborator, cache, interface | a false proof is accepted or a different statement is proved |
| frontend: parsing, macros, lowering to MIR, reading contracts | a different program is proved |
| MIR semantics, logic definitions, theorem statements | the theorem means less than it appears to mean |
| standard-library contracts | they are what exclude heap out-of-bounds and use-after-free |
| x86-64 and Linux models | executable does not match MIR |
| driver: what was checked versus what was written | one thing is proved, another is built |
| `rattle` binary, bootstrap, AnTT, musl | compiler may accept anything |
| Bazel, rules and caches, SHA-256; ready proofs marked `checked=take` | an old or unchecked proof is used |

Full table: `rattle/docs/THREAT_MODEL_DETAILS.md:204`.

Outside the protection (`THREAT_MODEL_DETAILS.md:97` onward): hostile `src/`, `specs/`, build files, Bazel dependencies, and an attacker on the build machine.

Foreign code (FFI) makes every imported contract an axiom; one false contract invalidates everything, including memory safety (`THREAT_MODEL_DETAILS.md:71`). Axioms are printed and written to `NAME.verdict.axioms`.

A contract may be read differently from what it means. The simplest example: `Some LIMIT` in a pattern binds a new variable and matches any `Some` (`THREAT_MODEL_DETAILS.md:114`). There is no command to “show what this clause means”; the docs recommend writing one's own claim, proving `refl`, and showing that it equals `main-guarantee` (:105-107).

The x86 model: only behavior relative to the model is proved; matching actual hardware and Linux is tested, not proved (`x86-model/README.md:57`, `x86-model/x86-user/docs/CLAIM.md:3`). The tested version is Lean, while the proof uses a copy in AnTT; equality is assumed (`rattle/docs/THREAT_MODEL.md`, “The machine”).

## 4.7. How Rattle bootstraps itself

The compiler is written in Rattle. The first step uses AnTT, so an existing Rattle binary is not needed (`rattle/bootstrap/README.md:3`).

| Stage | Built with | Output |
|---|---|---|
| 0 | Cargo | AnTT |
| 1 | AnTT | slow compiler without prover |
| 2 | stage 1 | full compiler |
| 3 | stage 2 | dev build |
| 4 | stage 3 | O3 |
| 5 | stage 4 | O3 again; must match stage 4 byte for byte |

Sequence: `rattle/bootstrap.sh:38-61`; comparison at :59.

Stage 1: the reference frontend (`rattle/reference`, a small compiler in AnTT) produces MIR, and the small backend `rattle/bootstrap/backend` produces an executable. The backend proof is in `rattle/bootstrap/proof`; AnTT checks it (`rattle/bootstrap/BACKEND.md:5`).

- The theorem: if MIR is for x86-64 and each chunk has a value, the chunks together form a file compiled from that MIR (`BACKEND.md:21`). `assemble.sh:104` checks the theorem and then computes the chunks.
- Layout “hints” are assembled by the unproved `Survey` script, and each chunk checks what it uses (`BACKEND.md:29`). This is a useful pattern: the untrusted part searches; the trusted part only checks.
- The reference frontend is not proved, and nothing shows that its MIR does not abort (`bootstrap/README.md:27`, `BACKEND.md`, “What is trusted”).
- The final `rattle` executable is **not covered by any theorem**: it links AnTT (Rust), and `bootstrap.sh` builds without checking proofs (`bootstrap/README.md:31`, `bootstrap.sh:61`).
- Assumption: stages 4 and 5 matching shows build stability, not compiler correctness.
- A ready compiler can be supplied (`./bootstrap.sh build/rattle`): faster, but then the compiler itself is trusted (`bootstrap.sh:14`).

### Rechecking

`rattle/bootstrap/recheck/recheck.sh` checks the verdict with AnTT itself, without the compiler binary, and compiles proved MIR with the small backend (`bootstrap/recheck/README.md:3`). Caches and the compiler that left them are not trusted if they could have changed the tree or AnTT (`recheck.sh:8`).

- Default `KERNEL` is `new`, meaning **the same fast kernel** (`recheck.sh:39`). The more independent check is only `KERNEL=both` (`recheck/README.md:15`).
- It does not work for programs with `async`, assembler, or foreign code.

## 4.8. The compiler's own proofs

Compiler crates have contracts and a theorem (`THREAT_MODEL_DETAILS.md`, “What the compiler's own proofs say”), but the main proved properties are:

- the “MIR -> bytes” step (`IsBuiltFrom`) if the file was made by a verdict;
- for the frontend and prover, only absence of undefined behavior and panics outside AnTT;
- nowhere is the link “source text -> MIR” or “contract -> its wording” proved;
- the verdict of `rattle` itself is weaker because AnTT is foreign code to it, with about 140 axioms (`THREAT_MODEL_DETAILS.md:52`).

`compiler/known` is an example of a cheaper defense without proof: tables are checked on input, after which readers cannot fail; a failure is an “internal error” (`rattle/compiler/known/README.md:3-9`).

## 4.9. What Anu could adopt cheaply

`../../tools/dokaz.py` already does the main thing: `assert!` becomes `requires`/`ensures`, and a witness is searched for contradictory requirements. Possible additions:

1. **Prove the program, not only the library.** `../../tools/dokaz.py` writes `rattle_library` and removes `main`; Rattle docs say library contracts should be relied on only through a proved program (`rattle/docs/THREAT_MODEL.md`, “Unlinked libraries”). Assumption: the listed gaps mostly require features Anu does not have. A cheap step is for the verdict to say “crate theorem” until `main` is proved.
2. **Show the contract that was actually proved.** The translator is part of the trusted base: a bug gives a proof of the wrong statement. Print generated `requires`/`ensures` beside the verdict for each procedure so a person or second agent can read them.
3. **Differentially check the translator by execution.** Run the `rustc` version of “proved” procedures on random inputs satisfying the requirements; any panic indicates a translator or trusted-base bug. A witness and `../../tools/fuzz.py` already exist.
4. **An adversarial twin for every translation rule.** In Rattle logic tests, most examples have a broken counterpart (`rattle/logic/README.md:88`). Some `verify` examples are already paired; make this a requirement for every new construct.
5. **A verdict with a passport.** In CI: an empty `ANTT_CACHE_DIR`, a check that the generated crate contains no handwritten proofs or axioms, and a recorded compiler hash. Also remember: “proved” does not mean “cannot overflow the stack”, so the program must still be run.

## 4.10. What was not read

- Proof generator code (`compiler/proving/*/src`, `antt-facade`) — only file names, headers, and selected lines. Goal generation was described from READMEs, not implementation.
- `compiler/antt`: only selected locations; no `specs` or `proofs` for `compiler/antt`, `known`, or `lemmas`.
- `rattle/logic`: root README, `checker`, parts of `statements` and `guarantees`, and excerpts from `Verified.antt`. Definitions and lemmas (hundreds of thousands of lines) were not read.
- `antt/`: README, most of `docs/overview.md`, beginning of `core-checker.md`. Kernel code, elaborator, `soundness-record.md`, and `docs/kernel/proved.md` were not read.
- `x86-model/`: README and the start of `x86-user/docs/CLAIM.md` only.
- `bootstrap/backend` and `bootstrap/proof`: file lists and the beginning of `Theorem.antt` only; selected lines from `steps.sh`.
- Windows copy: some symlinks are ordinary files containing a path, so they were not followed.
