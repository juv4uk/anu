<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

# Rattle-W0: a small-core profile in the spirit of Wirth

**Date:** 2026-12-23 · **Author:** AHAPXICT · **Status:** proposal for an experiment, not a description of current Rattle

## 1. Purpose

The earlier documents in this series — [RATTLE-AND-WIRTH-REVIEW-2026-12-23.uk.md](RATTLE-AND-WIRTH-REVIEW-2026-12-23.uk.md) and [RATTLE-WIRTH-ANALYSIS-2026-12-23.uk.md](RATTLE-WIRTH-ANALYSIS-2026-12-23.uk.md) — describe how Rattle is built, where its proofs stop, and which of Niklaus Wirth's principles apply to it. They stop at the level of direction and experiment sequence.

This document takes the next step and **applies** those principles: it states a normative small-core profile, **Rattle-W0** — the set of constructs, the grammar, the typing rules, the memory and error model, the lowering rules to an intermediate representation, the machine-dependent boundary, and a test matrix with acceptance criteria.

Nothing here changes upstream Rattle or the `juv4uk/rattle` fork. It is a design for a separate profile that can be implemented and checked independently.

## 2. Scope and what was actually verified

Verified directly in the sources on 2026-12-23:

| Item | State |
|---|---|
| `juv4uk/rattle` (fork) | Rust-like language with `requires` / `ensures` contracts in AnTT; contracts are lifted into obligations over MIR |
| Normative documents | `rattle/docs/REFERENCE.md` (528 lines), `GUIDE.md` (285), `THREAT_MODEL.md` (67), `THREAT_MODEL_DETAILS.md`, `MACROS.md` (54), `BY_HAND.md` |
| Trusted base | `rattle/reference/` — AnTT sources (Elaboration, Typing, Checks, Encoding, Program, Traits, Names, Prelude, Macros, mounts/assembler, mounts/object, mounts/triples) |
| Model and code | `rattle/compiler/`, `rattle/logic/`, `rattle/library/`, `x86-model/` (Lean + AnTT), `antt/` |
| Build | Bazel (`MODULE.bazel`, `BUILD.bazel`, `bootstrap.sh`); per `AGENTS.md` a full source build takes hours |
| Fork CI | workflows "Rattle bootstrap" and "Rattle experiments"; on 2026-12-23 the last three "Rattle experiments" runs succeeded (09:41, 09:51, 09:59 UTC), the one at 09:35 failed |

Not verified here: the complete normative grammar of Rattle's surface language (the docs do not present one as normative), the wall-clock time and outcome of a full compiler build, and the exhaustive list of existing language constructs. The grammar below is therefore a **design for the W0 profile**, not a quotation from Rattle; claims about current Rattle are marked as such.

## 3. Admission rule for a core construct

A construct enters W0 only when all four hold:

1. **Short and complete definition.** Its behaviour can be stated without referring to "that is how the implementation does it": grammar, types, evaluation, memory, errors.
2. **One mechanism.** No second construct in the core serves the same purpose.
3. **Visible cost.** What it lowers to in the IR is explicit and needs no hidden agreements.
4. **Provability.** Lowering rules can be stated, and later proved or independently checked.

If 1 or 4 fails, the construct stays out of the core even when it is convenient.

## 4. What the W0 core contains

### 4.1. Included

| Group | Constructs | Rationale |
|---|---|---|
| Modules | `MODULE`, explicit `IMPORT`, explicit export | Precise interfaces are Wirth's hardest architectural decision |
| Data | constants, variables, records, fixed-length arrays | Transparent memory model, no hidden allocation |
| Procedures | call, value parameters, result | One way to pass data |
| Control | `IF`, `WHILE`, `FOR` over an integer range, `RETURN` | Structured control without `goto` |
| References and aliases | `VAR` parameters and `POINTER TO` are two distinct mechanisms: the first passes a temporary alias; the second stores an address | Do not collapse them into one ownership rule; lifetimes, aliasing and deallocation need separate definitions. `NEW` / `DISPOSE` are not implemented in the prototype |
| Parameterisation | one mechanism: procedural parameter | Instead of templates, trait dispatch and macros at once |
| Contracts | `REQUIRES` / `ENSURES` as a separate optional layer | Rattle's idea kept, but separated from evaluation semantics |
| Boundary | a `SYSTEM` module: addresses, ports, machine instructions | Machine dependence stays visible and localised, as in Oberon |

### 4.2. Explicitly outside the core

Not in W0: the full Rust-like dialect; macros and procedural syntax extension; async and `Pin`; SIMD and processor-specific extensions; several ownership kinds (`Box`, `Rc`, `Arc`, borrow modes) at once; automatic trait-impl search; operator overloading; higher-order generics; exceptions.

This is not a verdict on those features. Each may return as its own profile (W1, W2, …) once measured benefit exceeds measured complexity — the way Wirth moved from Modula-2 to Oberon.

### 4.3. Notation

W0 is written in Oberon-like syntax, deliberately not Rattle's. A profile must be independent of upstream's syntactic habits; otherwise borrowing the form silently imports the complexity too.

## 5. W0 grammar

The EBNF below is a proposed W0 grammar, not a complete normative specification. It contains undefined nonterminals and does not fully match the reference interpreter's grammar. Until §5.1 is closed, it cannot be used as a compatibility contract.

```ebnf
module      = "MODULE" ident ";" [ImportList] {Decl} "END" ident "." .
ImportList  = "IMPORT" ident {"," ident} ";" .
Decl        = ConstDecl | TypeDecl | VarDecl | ProcDecl .

ConstDecl   = ident "=" ConstExpr ";" .
TypeDecl    = ident "=" Type ";" .
VarDecl     = IdentList ":" Type ";" .

Type        = ident | ArrayType | RecordType | PointerType | BasicType .
BasicType   = "INTEGER" | "BOOLEAN" | "BYTE" | "CHAR" .
ArrayType   = "ARRAY" ConstExpr "OF" Type .
RecordType  = "RECORD" FieldList {";" FieldList} "END" .
FieldList   = IdentList ":" Type .
PointerType = "POINTER" "TO" Type .

ProcDecl    = "PROCEDURE" ident [FormalParams] ["RETURNS" Type]
              ";" [Contract] {Decl} "BEGIN" StmtSeq "END" ident ";" .
FormalParams= "(" [FPSection {";" FPSection}] ")" .
FPSection   = ["VAR"] IdentList ":" Type .

Contract    = {("REQUIRES" | "ENSURES") Expr} ";" .
Stmt        = Assign | Call | IfStmt | WhileStmt | ForStmt | ReturnStmt | Block .
Assign      = Designator ":=" Expr .
Call        = ident [ActualParams] .
IfStmt      = "IF" Expr "THEN" StmtSeq {"ELSIF" Expr "THEN" StmtSeq} ["ELSE" StmtSeq] "END" .
WhileStmt   = "WHILE" Expr "DO" StmtSeq "END" .
ForStmt     = "FOR" ident ":=" Expr "TO" Expr "DO" StmtSeq "END" .
ReturnStmt  = "RETURN" [Expr] .
Block       = "BEGIN" StmtSeq "END" .
StmtSeq     = Stmt {";" Stmt} .

Designator  = ident {Selector} .
Selector    = "." ident | "[" Expr "]" | "^" .
Expr        = SimpleExpr [RelOp SimpleExpr] .
SimpleExpr  = ["+" | "-"] Term {AddOp Term} .
Term        = Factor {MulOp Factor} .
Factor      = number | string | "TRUE" | "FALSE" | "NIL"
            | Designator | "(" Expr ")" | "NOT" Factor .
```

Syntactic sugar that changes semantics — operator overloading, implicit conversions, automatic calls — is deliberately absent.
### 5.1. Open rules and divergence from the prototype

The EBNF references but does not define `ident`, `number`, `string`, `IdentList`, `ConstExpr`, `ActualParams`, `RelOp`, `AddOp` and `MulOp`. It also differs from the parser in `prototypes/rattle_w0/w0.py`:

| Area | EBNF draft | Prototype | Decision required |
|---|---|---|---|
| Exports | Explicit export is required by §4 and T7, but no production exists | `EXPORT` prefixes `CONST`, `TYPE`, `VAR`, `PROCEDURE` sections | Specify export syntax and scope |
| Declarations | Separate productions for `ident = ...` | `CONST`, `TYPE`, `VAR` sections with one or more declarations | Choose one syntax and align the parser |
| Local declarations | `{Decl}` permits every declaration kind | Inside procedures the prototype permits `VAR` only; nested `CONST`, `TYPE`, `PROCEDURE` are rejected | Define the complete set of local declarations |
| Literals | `string` exists but no string type is defined | `CHARLIT` is type-checked as `CHAR` | Define character/string, encoding and escaping, or remove the string form |
| Calls | `Call` is a statement only; no function call appears in `Factor` | Separate procedure-call and function-call expression forms exist | Add both forms and qualified-name rules |
| Lexing | Identifiers, numbers, comments and quoting are unspecified | Decimal integers, double-quoted `CHARLIT`, `(* ... *)` comments, Python `isalpha/isalnum` rules | Define lexer rules independently of implementation language |
| Expressions | `AddOp` / `MulOp` are undefined | Parser defines comparisons, `+ - OR`, `* DIV MOD AND`, unary `+ - NOT` | Specify precedence and associativity |
| Module boundary | Module initialisation is unspecified | Declarations end directly at `END name.`; there is no module-level `BEGIN` | Decide whether initialisation is forbidden or must be added |

Therefore §5 is a draft, not a complete normative grammar. The prototype implements its own bounded subset; passing its tests does not prove EBNF completeness or compatibility of all constructs. Specification, lexer, parser and tests must first be aligned.


## 6. Typing rules

| Rule | Statement |
|---|---|
| T1 | `x := e` requires identical types; no implicit conversion between `INTEGER`, `BYTE`, `CHAR` |
| T2 | An array index has type `INTEGER`; the bound is checked separately (§7) |
| T3 | A `VAR` parameter requires a variable argument of a compatible type; all others are by value |
| T4 | `POINTER TO T` is compatible only with `POINTER TO T`; `NIL` is compatible with any pointer |
| T5 | Dereference `p^` requires `p` to be a pointer; contracts additionally need a proved `p # NIL` |
| T6 | A call is checked against the declaration; the callee's body is invisible to the check (Wirth's module rule) |
| T7 | A module sees only exported names; a non-exported name used elsewhere is a type error |
| T8 | A contract expression is typed in the logic (Boolean), not in the execution language; its variables are parameters, the result, `old` values and loop invariants only |

T6 is not a formality: it forces contracts to be complete, because a call cannot peek at the implementation.

## 7. Memory and error model

1. **Two regions.** Static (constants, module variables) and the call stack. Dynamic memory only through `SYSTEM.NEW`.
2. **No garbage collector in the core.** Deallocation is explicit (`DISPOSE` in `SYSTEM`). A GC profile is a separate extension with its own proof.
3. **Bounds.** Index checks and `NIL` dereference are obligations, not a hidden runtime exception. With contract checking on they are goals; with it off they are explicitly disabled, and the program counts as partial.
4. **Errors.** No exceptions. An error is either a violated contract (an obligation) or an explicit return code. No stack-unwinding mechanism with implicit semantics.
5. **Definiteness.** Every variable is defined before it is read; checked statically for locals and an obligation for record fields.

## 8. Lowering rules to the IR

Every W0 construct has exactly one lowering rule. The IR must preserve:

| Invariant | Meaning |
|---|---|
| I1 | Every IR operation is typed; no implicit conversions at that level |
| I2 | Every memory read has an explicit source (local, field, element, `SYSTEM` address) |
| I3 | Side-effect order in the IR matches source order; no reordering without proof |
| I4 | Array bounds and `NIL` appear in the IR as explicit obligations, not as optimiser flags |
| I5 | An IR call contains no callee body; the link is the contract |
| I6 | Every lowering is readable backwards: from the IR one can recover the construct it came from |

I6 is the practical test against an "approximately equivalent" translation, which is Rattle's main gap today: source text → MIR is not proved.

## 9. The SYSTEM boundary

All machine-dependent operations sit in one `SYSTEM` module, each with its own contract:

- `ADR(v)` — address of a variable; contract: `v` is not a stack local that outlives the call;
- `GET(a)` / `PUT(a, x)` — read and write through an address; contract: the address lies in an allowed region;
- `NEW(p)` / `DISPOSE(p)` — dynamic memory (not implemented in the reference);
- `BITAND`, `BITOR`, `LSH`, `RSH` — bit operations;
- `CALL(addr, args)` — external call; contract: the list of environment assumptions.

Each `SYSTEM` operation carries its own assumptions and its own test matrix. An external function does not become proved because its contract was written as an axiom: an axiom is a debt, not a result.

## 10. Test matrix and acceptance criteria

The matrix defines future acceptance criteria for complete W0. It contains behavioral checks and one informational timing measurement; passing the partial prototype does not mean the whole profile is implemented.

| # | Test | Expectation |
|---|---|---|
| 1 | Minimal `MODULE … END` module | `check` accepts the module and emits textual IR; no machine code is generated |
| 2 | Implicit `INTEGER` → `BYTE` conversion | Type error (T1) |
| 3 | Reading an undefined local | Definiteness error (§7.5) |
| 4 | Out-of-bounds index without proof | `run` exits with code 2; the obligation is not hidden |
| 5 | Dereferencing `NIL` without proof | `run` exits with code 2; the obligation is not hidden |
| 6 | Access to a non-exported name of another module | Type error (T7) |
| 7 | Contract weaker than the actual body | Runtime `ENSURES` violation during interpretation, exit code 2 |
| 8 | Loop with `ENSURES` but no invariant | `check` reports an open obligation; it is not treated as proved |
| 9 | Forbidden local-variable use with `SYSTEM.ADR` | `run` rejects the operation with code 2 |
| 10 | Two identical `dump` runs | Textual IR and SHA-256 match; no machine binary is produced |
| 11 | A program outside W0 (e.g. a macro) | Explicit refusal naming the construct |
| 12 | Time to check the minimal module | Informational `check` timing; not a compiler-build acceptance test |

Tests 4, 5 and 8 check the essential property: the profile may not silently turn the unproved into the proved.
Prototype clarification: check #1 runs `check` and emits textual IR; it does not compile machine code. Checks #4, #5 and #9 use `run` and exit with code 2. Check #7 detects an `ENSURES` violation during interpretation. Check #10 compares textual IR from two `dump` runs. Check #12 measures `check` time and has no PASS/FAIL threshold. `tests_w0.py` has an extra sanity scenario labelled #13; it is counted among 12 behavioral checks together with the nine basic scenarios, scenario #11 and the separate determinism check.


### 10.1. Implementation status on 2026-12-23

The profile has a partial executable reference: `prototypes/rattle_w0/` contains
an interpreter (`w0.py`, one file using only the Python standard library) and
`tests_w0.py`. It checks a subset of constructs and rules; it is not a full
implementation of the profile or a machine-code generator.

| Check | Result |
|---|---|
| Prototype behavioral checks | 12 of 12 pass in `tests_w0.py`: 11 `CASES` scenarios and a separate comparison of two `dump` runs |
| Time to check the minimal module | about 35 ms in the recorded `check` run; informational, with no PASS/FAIL threshold |
| IR determinism | two `dump` runs produce the same textual IR and SHA-256 |

Implemented: modules with explicit `EXPORT`, constants, variables, records,
fixed-length arrays, `IF` / `WHILE` / `FOR`, procedures with `VAR` parameters,
`RETURNS`, pointers without allocation, rules T1–T7, local definiteness,
runtime `REQUIRES` / `ENSURES` checking, the `SYSTEM` boundary (`ADR`, `GET`,
`PUT`, `BITAND`, `BITOR`, `LSH`, `RSH`, `WRITE`, `WRITELN`), and a textual
lowering to IR with invariants I1–I6.

Not implemented (deliberate debt): `SYSTEM.NEW` / `DISPOSE`, procedural
parameters, execution of cross-module variable access (statically checked only),
a target-code generator, and any proof of obligations.

So the reference shows one thing only: the profile is small enough to implement
and check, and its rules do not let the unproved through silently. It does not
establish that W0 is fit for systems programming.

## 11. Mapping onto the experiment sequence

| Stage from [REVIEW §10](RATTLE-AND-WIRTH-REVIEW-2026-12-23.uk.md#10-пропонована-послідовність-експерименту) | Artifact in this document | Readiness |
|---|---|---|
| 1. Core boundary | §4 (included and excluded) | done as a proposal |
| 2. Specification | §5–§9 (grammar, types, memory, lowering, boundary) | draft; unresolved rules and parser differences remain (§5.1) |
| 3. Reference implementation | `prototypes/rattle_w0/w0.py`, tests 1–3, 10–12 | partial: the W0 subset executes, 12 of 12 tests pass |
| 4. Intermediate representation | §8 (I1–I6) | not started |
| 5. Contracts | §6 T8, §10 tests 4, 5, 7, 8 | not started |
| 6. Target code | §9 | not started |
| 7. Extensions | §4.2 (the W1+ queue) | not started |

## 12. Risks

1. **The profile may be too small for real tasks.** Extensions are then admitted by the §3 rule, not because they are convenient.
2. **Divergence from Rattle.** W0 is not compatible with Rattle's syntax; it is a profile of ideas, not a dialect. Porting it back upstream is not planned.
3. **The reference compiler can become an end in itself.** The criterion is comprehensibility and checkability, not speed; optimisation is a separate profile.
4. **The temptation to call axioms proof.** §9 and tests 4, 5, 8 are the guard.

## 13. What this document does not do

- It does not change Rattle's code, licences, NOTICE or authorship.
- It does not add `rattle` to `.gitmodules` or make it an ecosystem dependency.
- It does not claim the whole W0 profile is implemented or proved; only a partial interpreter with measurements and tests exists (§10.1).
- It does not claim W0's grammar matches Rattle's — it is deliberately different.

## 14. Next step

The first step is done: the reference interpreter in `prototypes/rattle_w0/` executes a subset of the profile and passes all 12 §10 tests. Next steps, in order of usefulness: `SYSTEM.NEW` / `DISPOSE` with a region contract, procedural parameters, static discharge of bound and `NIL` obligations instead of runtime checks, and only then a target-code generator. The claim "Wirth's principles have been applied" refers to the profile and the reference, not to a proved language.

## 15. Sources

### Rattle and AnTT
- `juv4uk/rattle`: `README.md`, `AGENTS.md`, `rattle/README.md`, `rattle/docs/REFERENCE.md`, `rattle/docs/GUIDE.md`, `rattle/docs/THREAT_MODEL.md`, `rattle/docs/THREAT_MODEL_DETAILS.md`, `rattle/docs/MACROS.md`, `rattle/reference/` (state on 2026-12-23).
- Fork CI `juv4uk/rattle`: workflows "Rattle bootstrap", "Rattle experiments" (checked 2026-12-23).

### Niklaus Wirth
- *From Modula to Oberon* (1990).
- *The Programming Language Oberon* (2013/2016 revision).
- *A Plea for Lean Software* (1995).
- *Compiler Construction* (1996; revised 2017).

### Ecosystem documents
- [RATTLE-AND-WIRTH-REVIEW-2026-12-23.uk.md](RATTLE-AND-WIRTH-REVIEW-2026-12-23.uk.md) — technical review and direction of simplification.
- [RATTLE-WIRTH-ANALYSIS-2026-12-23.uk.md](RATTLE-WIRTH-ANALYSIS-2026-12-23.uk.md) — language study and assessment against Wirth's principles.
- [../COMPUTING-ECOSYSTEM-ARCHITECTURE-2026-09-15.uk.md](../COMPUTING-ECOSYSTEM-ARCHITECTURE-2026-09-15.uk.md) — the ecosystem architecture within which the profile's relevance is judged.
