<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

# ADR-007: The small core as an agent-friendly Rust dialect

[Ukrainian version](2026-12-23-rattle-core-subset.uk.md)

**Status:** ACCEPTED (owner decision)
**Date:** 2026-12-23; decision 1 amended on 2026-12-24
**Author:** AHAPXICT
**Scope:** Research in the Anu repository root. This does not change SENS, CML IR or backend, the WSM ABI, or the \`juv4uk/rattle\` fork.

## Context

Rattle is a third-party language (Copyright 2026 Anthropic PBC, Apache 2.0). It has a Rust-like surface, proof contracts, and a compiler written in the language itself. It is large, and a build without proofs in its native dialect does not check bounds and overflow (confirmed by execution; see [anu/README.md](../../README.md)).

## Decision

1. **A Rust dialect (subset).** The language is defined by our report and grammar, not by a compiler. Every core program is a Rust program; \`rustc\` is the primary compiler and Rattle is the second compiler.
2. **As small and simple as possible.**
3. **Based on Niklaus Wirth's principles.**
4. **As convenient for agents as possible.**
5. **The language describes itself to the agent.**

### Why decision 1 changed (2026-12-24)

The original decision was “a Rattle subset”. Rattle takes a long time to build itself (two CI jobs took 199 and 94 minutes), while 49 of 51 language tests passed under \`rustc\` in about a minute without behavior changes. The two differences were that \`rustc\` does not require \`derive(Drop)\` and reports oversized output differently. The language must therefore not depend on one compiler, and programs must not contain rituals specific to one compiler.

The area where the language can compete with Rattle is proofs. This is a direction, not a current property: today the project has a form checker, tests, comparisons with an independent evaluator, and runtime stops on errors.

## Consequences of the decision

The following are working rules derived from the decisions. They can be refined without changing the decisions themselves.

### Small (decision 2)

- Admit a construct only when there is an example that cannot be written without it.
- Use one mechanism for each task.
- Keep the grammar small enough to read in one pass.

### Wirth's principles (decision 3)

- Write a short, complete definition of a construct before implementing it.
- Access to the machine and system is available only through the narrow \`system\` module.
- Keep the reference implementation simple and independent; compare other implementations against it.
- The language checks itself and eventually builds itself.
- Forbid hidden resources and silent substitutions: an overflowing buffer stops the program.

### For agents (decision 4)

An agent must write a correct program from a short description and fix it from an error message without guessing.

- The complete language description fits in one small file that the agent reads in full.
- Anything outside the grammar is rejected with a line number and a reason. Nothing is accepted approximately.
- One command checks, builds, and runs; repeating it produces the same result.
- Runtime errors stop the program with an explanation. Overflow checks are enabled in every compiler.
- Every construct has a working example; every prohibition has a rejection example.

### Self-describing (decision 5)

The agent should not need the repository, documents, or prior memory of the language. It obtains everything it needs from the language itself.

- Running the language command without a program prints the complete description: grammar, constructs, prohibitions, the \`system\` module, and examples.
- Every rejection says what was expected and how to write an allowed alternative.
- The description is generated from the same source as checking, so it cannot contradict the checker.

## Status at the date of the decision

Available at the time: the core list ([CORE.md](../CORE.md)); a grammar and reference checker in Python; a checker written in the core that accepts itself and matches the reference checker on thousands of programs; the \`Checked\` dialect; eight examples and seventeen rejection examples.

Items that did not yet meet the decisions:

- Type and evaluation rules were in a short report ([language.uk.md](../reference/language.uk.md)), not formally or completely specified.
- Since 2026-12-24, the checker written in the core reports the same column and gives the same hints as the reference checker (compared by \`run_tests.py\`), but it does not list everything it expected. Type errors come from the compilers and differ between them.
- The language did not fully describe itself: \`--opys\` and hints from both checkers were available, but type errors outside the common list had no advice.
- \`println!\` and \`derive\` are macros, although custom macros are excluded.
- The compiler itself accepts unsupported constructs; only \`tools/core.py\` enforces the boundary.
- The first agent measurement ([agent test](../../experiments/agent-evaluation/README.md)) solved five of six tasks on the first attempt and the sixth on the second. The agent knew Rust, so this does not prove that the description is self-sufficient.
- Without type conversions, a byte from input can be converted to a number only with a loop.

## Consequences

- The core is deliberately poorer than Rust; some programs take longer to write.
- The core depends on external compilers until it has its own, but it does not depend on only one compiler.
- Open questions: the name; whether to add \`enum\` with \`match\`; whether contracts should be a separate layer.

## Verification of decision 4

Give an agent only the core description and several tasks. Count how many attempts it needs before a program passes the checker, compiles, and produces the correct answer.

## Verification of decision 5 (2026-12-23)

A fresh agent given only \`--opys\` wrote five of five programs correctly on the first attempt and correctly identified the sixth task as impossible ([measurement](../../experiments/agent-evaluation/2/README.md)). Text output from bytes was added at the same time (\`system::pysaty\`). The remaining issue then was that the checker written in the core did not provide hints; it has done so since 2026-12-24.

Fifteen common compiler errors now produce the same advice on how to fix the program in both \`rustc\` and Rattle (\`tests/core/errors\`, 2026-12-24). The advice appears in \`--opys\`. Errors outside this list still have no hint.
