<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

# Rattle and Niklaus Wirth's principles: technical study and simplification direction

**Research author:** AHAPXICT  
**Snapshot date:** 2026-12-23  
**Status:** research report; not an ADR, ratified specification, or decision to integrate Rattle into the ecosystem.

## 1. Conclusion

Rattle is an ambitious Rust-like systems programming language with contracts, proofs, and a formally verified compiler backend. Its most valuable idea is the combination of typed systems code with explicit preconditions, postconditions, and proofs. Its main weakness is the gap between the strength of its advertised guarantees and the actual limits of its trusted base.

Applying Niklaus Wirth's principles does not mean mechanically rewriting Rattle in Oberon or removing every advanced construct. It means asking of each language feature: does it provide essential expressive power, and does that justify its cost in language semantics, compiler implementation, proof infrastructure, documentation, and maintenance?

**Recommendation:** keep Rattle as a separate research fork and a source of ideas. Do not make it a WSM dependency or an integrated ecosystem component. To experiment with Wirth's principles, define a small language core independently rather than adopting the whole contemporary Rattle system. First address Rattle's conceptual gap: formally define the source language semantics and prove the lowering to MIR.

## 2. Scope and source snapshot

At the time of this review:

- juv4uk/rattle is a fork of anthropics/rattle;
- the upstream initial release is 3237c1496bb7566637d2bacf51c67d8c984d4e56;
- the reviewed fork main is 5f144d5927af7e31e86add4f1be760f7f541dc5;
- juv4uk/ecosystem master is bd34fe603ef29e6e13fcfc665bd9bc835a385e37;
- rattle is absent from .gitmodules and from the integrated component list in ecosystem.

The review covered the language overview, guide, reference, threat model, detailed known-issues record, AnTT documents, bootstrap, program logic, MIR, backend, foreign calls, assembly, standard libraries, examples, and cited research. Niklaus Wirth's primary sources were checked separately.

**Limit:** this is a documentary and architectural review. It is not an independent line-by-line audit of every file in Rattle, AnTT, and the x86 model, and it does not independently verify every upstream mathematical claim. The report distinguishes documentation facts, CI results, and architectural conclusions.

## 3. Origin, status, and licensing

Rattle's root README calls it a research preview that is not maintained as a regular product and is not accepting contributions. It also explicitly warns against production deployment or verification of hostile code because no security audit has been performed.

The fork has six commits on top of the initial upstream release. They primarily cover:

- splitting the bootstrap into GitHub Actions stages;
- correcting the bootstrap splitter script;
- publishing the built compiler;
- three small contract examples;
- passing the built compiler to a separate proof job;
- preserving checked-proof caches between runs.

Those six commits do not modify the language core, MIR semantics, frontend, AnTT, or processor model. They establish work on build automation and proof examples, not an independent redesign of Rattle.

The upstream root LICENSE is Apache-2.0; NOTICE and local notices preserve attribution for third-party material. Forking does not turn Anthropic's code or other authors' work into the fork owner's original work. This report is a separate authored research document and does not change the licenses of Rattle, AnTT, or bundled dependencies.

Sources: [Rattle repository](https://github.com/juv4uk/rattle), [upstream](https://github.com/anthropics/rattle), [LICENSE](https://github.com/juv4uk/rattle/blob/main/LICENSE), [NOTICE](https://github.com/juv4uk/rattle/blob/main/NOTICE), [fork comparison](https://github.com/juv4uk/rattle/compare/3237c1496bb7566637d2bacf51c67d8c984d4e56...5f144d5927af7e31e86add4f1be760f7f541dc5).

## 4. Rattle's structure

The project contains four related but distinct parts.

1. **Rattle** — an executable Rust-like language. It includes structures, enums, pattern matching, generics, traits, closures, async, SIMD, ownership, and borrowing.
2. **AnTT** — a separate dependent type theory and proof assistant. Contracts, specifications, and proofs are written in AnTT; they are not executed as Rattle code.
3. **MIR and program logic** — an intermediate representation on which execution properties and proof obligations are formulated.
4. **The x86/Linux model and backend** — a formal model of the target processor and Linux process, and the lowering from MIR to executable code.

A typical crate separates:

- src/ — executable code;
- specs/ — definitions used by contracts;
- proofs/ — proofs;
- lemmas/ — proofs available to other crates;
- BUILD.bazel — build rules.

This separation is a strength: code, statements of properties, and proofs do not collapse into one textual layer. It also creates three separate objects that must be understood and checked: implementation, specification, and proof.

### 4.1. Contract model

Rattle uses requires for preconditions and ensures for postconditions. Attributes such as #[never_panics] and #[total] add promises about panic and termination.

A contract is not a run-time check. It creates obligations for the prover. When the type system cannot establish an operation's safety, the program must supply a proof.

This can describe array bounds, overflow, structure invariants, function behavior, some thread properties, and selected effects.

An important limit: #[total] does not mean that the real process is guaranteed to finish unconditionally. A system call can block; therefore totality does not cover arbitrary I/O. Exhaustion of memory, stack, threads, or generic-type tables may also abort execution.

### 4.2. Size of the language core

Rattle inherits a substantial amount of Rust-like complexity: generics, traits, implementation lookup, macros, closures, async, pinning, SIMD, a Rust dialect, low-level pointers, and unsafe.

The reference contains many special rules and restrictions. Missing features include repr(C) for field-carrying enums, union, repr(packed), asm!, core::arch, procedural macros, build scripts, and a package manager. Parts of the standard library lack functional contracts, and system-call coverage is incomplete.

This does not make Rattle worthless. It means that its actual core is large, and its claimed universality exceeds the readiness of some components.

## 5. Where the proofs actually end

This is the decisive part of the Rattle assessment.

### 5.1. Source text → MIR is not proved

The documentation explicitly says that formal semantics exist for MIR, but not for the Rattle source language. The frontend translates source text into MIR, and that translation remains trusted.

Therefore, MIR properties can be proved for an intermediate program that does not match the programmer's intent. In that case, the proof is correct about a different program.

This is the main gap in the end-to-end verification claim. A proved backend does not close it.

### 5.2. MIR → machine code is proved within the model

The backend has a formal theorem about preserving MIR semantics down to machine code. This is substantial work. But it applies under defined conditions, to specified program classes and a processor model. It does not automatically prove the frontend, compiler driver, external libraries, or real hardware.

### 5.3. AnTT is a separate trusted complex

AnTT includes a kernel, elaborator, cache, serialization, term tables, tactics, interfaces, and a rechecking program.

AnTT's own documents state that the main kernel and elaborator were recently rewritten, and that testing does not replace proofs of their properties. The secondary antt-core kernel has a separate theorem, but its proof and part of the checking process are unpublished. The theorem also does not cover all rules of the main kernel, arbitrary axioms, or the complete build process.

The detailed record describes historical cases where false statements were accepted, cache defects, contract-reading errors, and unresolved ways in which an axiom's meaning could change. This does not mean every listed issue is still open: upstream distinguishes fixed and unresolved cases. It does mean that the tool's own authors require careful handling of caches, axioms, dependency order, and rechecking.

### 5.4. Foreign calls are an axiomatic boundary

A foreign function's contract becomes an axiom. If it is false, the program's guarantees may fail, including memory safety. In such cases, the proof does not cover the entire real executable: external code, linking, libraries, and adapters remain outside the proof.

### 5.5. The processor and Linux model is not proved against reality

The x86 and Linux model is a formal object, but correspondence with real processors and Linux is tested and rests on assumptions. Its documentation notes incomplete hardware coverage, unmodelled executions, side channels, timing properties, and other limits.

The correct form of the claim is therefore: "proved about MIR, under the trusted base and the model's assumptions." It is not "proved to work correctly on every real processor."

### 5.6. Safety is not progress

The threat model acknowledges that even a proved program may overflow its stack or exhaust resources. It may abort before doing useful work. #[total] does not make arbitrary system calls non-blocking.

A build without proofs (proved = False or --unproved) has none of the stated guarantees: even code that appears safe may corrupt memory.

## 6. Build and operational cost

Rattle targets x86-64 Linux with AVX2. Its documentation requires network access, GCC, Bazelisk, around 16 GiB of RAM, and around 10 GB of disk for basic work. A complete source build needs approximately 32 GiB of RAM and several hours. The full test suite has greater requirements.

Bootstrap uses Cargo/Rust to build AnTT, after which AnTT creates the first compiler and later stages are compiled by Rattle. Byte-for-byte equality of the last two optimized builds is a useful reproducibility check, but it is not a proof that the resulting executable is correct.

The fork's CI confirmed:
- successful bootstrap of all stages;
- byte-for-byte equality of the final two optimized builds;
- acceptance of two small true contracts;
- rejection of one deliberately false contract.

This confirms that the current experimental pipeline works. It does not establish soundness of the entire language or AnTT.

One more integration detail: the fork's workflow uses a Python script to split the bootstrap, while the toolchain depends on Rust, Cargo, GCC, Bazel, and Linux. This does not match the WSM workflow's FPC-oriented design and its requirement to keep Python out of CI. This is not criticism of upstream's choices for its own goals; it is a concrete reason not to transplant its build architecture into WSM unchanged.

Sources: [language README](https://github.com/juv4uk/rattle/blob/main/rattle/README.md), [bootstrap](https://github.com/juv4uk/rattle/blob/main/rattle/bootstrap/README.md), [successful bootstrap CI](https://github.com/juv4uk/rattle/actions/runs/51244830539), [successful contract checks](https://github.com/juv4uk/rattle/actions/runs/51302373419).

## 7. What Wirth's principles actually mean

Primary sources: Niklaus Wirth, *From Modula to Oberon* (1990); *A Plea for Lean Software* (1995); *The Programming Language Oberon* (revision 2013/2016); *Compiler Construction* (1996, revised 2017).

They suggest the following engineering rules.

1. **Essentials first.** A feature should stay in the core only when its benefit justifies the complexity it adds to the language, compiler, and maintenance.
2. **A small but complete definition.** The specification should be concise while defining every important rule. A short text that leaves key cases undefined is not simplicity.
3. **Abstraction independent of mechanism.** Language semantics should be formulated independently of a specific processor. Machine-specific features belong in a separate, explicitly marked layer.
4. **Strong types.** Static typing helps detect inconsistencies before execution, change structures with less risk, and preserve module boundaries.
5. **Modularity and precise interfaces.** The hardest architectural task is decomposing a system into modules without duplicating functions. Exported types must be handled consistently.
6. **Few basic primitives, deliberate extensions.** Independent mechanisms for similar tasks should not multiply.
7. **Complexity must remain understandable.** A system that cannot be understood as a whole, or at least in its main details, risks becoming unmanageable.
8. **Iteration and real use.** A specification should not be treated as infallible merely because it was written before implementation. Tests and experience must be able to change the design.
9. **Quality for human readers.** A program should be written and polished for people, not only for a compiler.

In *From Modula to Oberon*, Wirth explains that Oberon became simpler than Modula-2 not by impoverishing its design, but by removing features that added complexity without enough expressive power. At the same time, Oberon gained an important type-extension mechanism — extensible records.

It is therefore incorrect to attribute to Wirth the claim that "all OOP is bad" or that "all abstractions should be removed." He used type extension, modules, and abstract data types. His criterion was conceptual simplicity, not a blanket ban on a particular style.

Wirth's simple compiler is not an end in itself. In *Compiler Construction*, he shows how a small language core, a simple target processor, and a comprehensible method such as recursive descent make it possible to explain the whole compiler and understand the path from source text to machine code.

## 8. Rattle through Wirth's lens

| Criterion | Rattle today | Assessment |
|---|---|---|
| Strong static typing | Present | Strength; preserve it |
| Modules and separate contracts | Present, but layered | Preserve clear boundaries; simplify the dependency graph |
| Few mechanisms | Many Rust-like mechanisms | Largest opportunity for reduction |
| Complete abstract semantics | MIR is formalized; the source language is not | Critical gap |
| Understandable compiler | Self-hosting and multi-stage bootstrap, but a large trusted base | A small reference compiler is needed |
| Concise complete specification | Many reference rules and exceptions | A small normative core is needed |
| Low-level operations | unsafe, FFI, assembly | Isolate and constrain them |
| Portability | Currently x86-64 Linux | Not suitable as a universal system language |
| Simple reproducible build | Rust + AnTT + Bazel + Python helper + Linux | Does not fit WSM's minimal FPC pipeline |

Rattle already follows some of Wirth's principles: static typing, modules, explicit contracts, separation of implementation and specification, and a formalized intermediate representation. Its main conflict with these principles is not the existence of proofs. It is the scale of the system, the number of interdependent mechanisms, and the fact that source semantics are not proved down to MIR.

## 9. How to apply Wirth's principles to Rattle

Do not begin by mass-deleting features from upstream. Without usage tests, that could remove necessary expressive power. Instead define a separate Wirth profile for Rattle — a small core that can be implemented, explained, and checked independently.

### 9.1. Language core

A first profile could include:

- modules with explicit IMPORT and exports;
- statically typed constants, variables, and procedures;
- records and arrays with a clearly defined memory model;
- a restricted set of pointers/references with transparent ownership rules;
- simple conditions, loops, and calls;
- one consistent parameterization mechanism;
- precondition and postcondition contracts as a separate, optional verification layer.

This is not a finished specification for a new language; it is an initial experiment scope. Each construct must be evaluated against real examples and implementation cost.

### 9.2. Move out of the core; do not necessarily delete

Initially keep outside the minimal core:

- the full Rust dialect;
- complex macros and procedural syntax expansion;
- async and complex Pin rules;
- SIMD and processor-specific extensions;
- complex automatic trait implementation lookup;
- multiple mechanisms for comparison, ordering, and dispatch.

These facilities may exist in extensions or separate profiles once their value is demonstrated. This does not imply automatically removing them from upstream Rattle.

### 9.3. Specification must precede trust

Each core construct needs:

1. grammar;
2. typing rules;
3. evaluation rules;
4. memory model and error behavior;
5. exact lowering rules to the intermediate representation;
6. tests that check the implementation against those rules.

The frontend must translate a program according to defined rules, not into "approximately equivalent MIR". Until this gap is closed, an end-to-end proof of the source program should not be claimed.

### 9.4. A small reference implementation

Build a small reference compiler or interpreter:

- simple lexer;
- recursive descent where the grammar permits it;
- one typed intermediate format;
- transparent symbol and type tables;
- one baseline code generator;
- independent tests for every stage.

The optimized compiler may evolve separately, but its result must be checked against the reference semantics. Optimization should not be a prerequisite for understanding the program.

### 9.5. Low-level capabilities through a narrow boundary

Wirth isolated machine-dependent operations in a SYSTEM module and emphasized that this dependency should be visible. Rattle can similarly isolate:

- hardware instructions;
- FFI;
- address arithmetic;
- device access;
- system calls;
- assembly.

Each such boundary should have its own contract, assumption list, and test matrix. An external function should not become "proved" merely because its contract was written as an axiom.

### 9.6. A simple build pipeline

Do not transplant the full Rattle toolchain into WSM: Rust/AnTT/Bazel/Python helper and an x86-64 Linux dependency do not match the current FPC-oriented architecture.

For a Wirth-style core experiment in WSM, its initial compiler should use tools already suitable for the project, with a small seed, transparent stages, reproducible results, and a byte-for-byte bootstrap check. Self-hosting is a control mechanism, not a proof of correctness.

## 10. Suggested experiment sequence

| Stage | Result | Exit condition |
|---|---|---|
| 1. Core boundary | List of allowed constructs and deferred features | Every construct has a concrete example and an explained cost |
| 2. Specification | Short document: grammar, types, evaluation, memory | No undefined rules in the declared subset |
| 3. Reference | Interpreter or small compiler | Syntax, type, and evaluation tests pass |
| 4. Intermediate form | Unambiguous MIR/IR with checkable invariants | Differential tests against the reference |
| 5. Contracts | Small precondition/postcondition checker | Negative examples are consistently rejected |
| 6. Target code | Baseline backend without premature optimization | IR correspondence is proved or independently checked |
| 7. Extensions | Selective addition of advanced features | Each feature reduces total complexity or justifies its cost through measured value |

### Stop criteria

Stop or narrow the experiment when:

- a new construct requires several special mechanisms merely to explain its semantics;
- its behavior cannot be defined precisely and concisely;
- the compiler cannot check correspondence between source and intermediate form;
- successful builds require a large hidden dependency set that cannot be reproduced;
- safety depends on unverified axioms or undocumented assumptions.

## 11. Decision for ecosystem and WSM

1. Keep rattle as an external research fork; do not add it to .gitmodules or make it a required dependency.
2. Borrow ideas from Rattle — contracts, separate specifications, invariant checks, and proof of transformations — only after independently simplifying and validating them.
3. Apply Wirth's principles to a future small language core: simple types, modules, explicit interfaces, few primitives, compact complete semantics, and a small reference implementation.
4. Do not transplant full AnTT, the Rust toolchain, Bazel, or the Python bootstrap into WSM.
5. Do not change Rattle's authorship, licenses, NOTICE, or upstream code as part of this research.

**Final assessment:** borrow Rattle's discipline of contracts and proofs, not its current scale as a ready-made architecture. The best result of applying Wirth's principles is not "Rattle with fewer features", but a small, precisely defined core whose compiler and semantics can be understood and checked as a whole.

## 12. Sources

### Niklaus Wirth's primary sources

- N. Wirth, [From Modula to Oberon (ETH Zürich, 1990)](https://doi.org/10.3929/ethz-a-000564136) — reasons for removing redundant features, abstraction, modules, and type extension.
- N. Wirth, [A Plea for Lean Software (IEEE Computer, 1995)](https://cr.yp.to/bib/1995/wirth.pdf) — nine lessons on strong typing, modular decomposition, small primitives, system understanding, and code quality.
- N. Wirth, [The Programming Language Oberon (rev. 2013/2016)](https://free.oberon.org/files/Oberon_Report.pdf) — concise language description, modules, and type rules.
- N. Wirth, [Compiler Construction (1996; revised 2017)](https://www.projectoberon.net/wirth/CompilerConstruction/CompilerConstruction.pdf) — recursive descent, grammar, typing, and the path to machine code.
- N. Wirth, [50 years of Pascal (ETH Zürich, 2021)](https://inf.ethz.ch/department/history/meilensteine-forschung/50years-pascal.html) — historical context and the role of compilers and modules.

### Rattle and fork documentation

- [Repository README](https://github.com/juv4uk/rattle/blob/main/README.md)
- [Rattle guide](https://github.com/juv4uk/rattle/blob/main/rattle/docs/GUIDE.md)
- [Language reference](https://github.com/juv4uk/rattle/blob/main/rattle/docs/REFERENCE.md)
- [Threat model](https://github.com/juv4uk/rattle/blob/main/rattle/docs/THREAT_MODEL.md)
- [Detailed threat and issue record](https://github.com/juv4uk/rattle/blob/main/rattle/docs/THREAT_MODEL_DETAILS.md)
- [AnTT README](https://github.com/juv4uk/rattle/blob/main/antt/README.md)
- [AnTT soundness overview](https://github.com/juv4uk/rattle/blob/main/antt/docs/overview.md)
- [AnTT proved kernel](https://github.com/juv4uk/rattle/blob/main/antt/docs/kernel/proved.md)
- [Rattle bootstrap](https://github.com/juv4uk/rattle/blob/main/rattle/bootstrap/README.md)
- [MIR program logic](https://github.com/juv4uk/rattle/tree/main/rattle/logic)
- [Verified backend](https://github.com/juv4uk/rattle/tree/main/rattle/compiler/backend/refinement)
- [Related work list](https://github.com/juv4uk/rattle/blob/main/rattle/RELATED_WORK.md)
- [Bootstrap CI](https://github.com/juv4uk/rattle/actions/runs/51244830539)
- [Three-contract CI](https://github.com/juv4uk/rattle/actions/runs/51302373419)

### Ecosystem documents

- [AGENTS.md](https://github.com/juv4uk/ecosystem/blob/master/AGENTS.md)
- [Bilingual documentation policy](https://github.com/juv4uk/ecosystem/blob/master/docs/policy/BILINGUAL-DOCUMENTATION-POLICY.md)
- [Computing ecosystem architecture](https://github.com/juv4uk/ecosystem/blob/master/docs/COMPUTING-ECOSYSTEM-ARCHITECTURE-2026-09-15.uk.md)
