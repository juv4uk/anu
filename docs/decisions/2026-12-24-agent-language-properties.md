<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

# ADR-008: Six properties of a language for agents

[Ukrainian version](2026-12-24-agent-language-properties.uk.md)

**Status:** Items 1, 2, and 4 ACCEPTED. Item 1's counterexample extraction, CI-log output, and GitHub Actions step summary are implemented in the active shell-based Rattle proof runner; surfacing it beside a compiler hint remains open. Item 2 is implemented in that runner: each `requires` function needs a direct-call witness that Rattle proves; missing or unproved evidence cannot be counted as `prove`. Item 4 is implemented as a repository-side check of direct module dependencies, not as a compiler guarantee. Items 3, 5, and 6 are PROPOSED.
**Date:** 2026-12-24
**Author:** AHAPXICT
**Scope:** Research in the Anu repository root; extends [ADR-007](2026-12-23-rattle-core-subset.md). It does not change SENS, CML IR, or the \`cml\` backend.

## Origin

The owner showed a frame from a third-party video about an “ideal language for agents” with six properties. The list is treated as questions for our language, not as claims about Rattle or any other language; those languages were not evaluated here.

## State at the time of writing

| Property | State | Details |
|---|---|---|
| 1. Diagnostics with counterexamples | Partial | The Rattle prover reports values where a condition is false (\`known.args.b = 0\`). This is visible only in the raw CI log. \`rustc\` reports an error location and a hint, but no counterexample. |
| 2. Checking specifications themselves | **Missing** | Contradictory requirements (\`x < 1\` and \`1 < x\`) make anything appear “proved”: the [contradiction](../../tests/verification/contradiction/core.anu) example was accepted even though its body overflows. |
| 3. Resource contracts | Partial | Loop termination can be proved with a measure; the language has no heap. There are no limits on steps, time, or recursion depth; stack overflow merely stops the program. |
| 4. Architecture contracts | Partial | \`mod\` and \`pub\` hide unmarked items; a file-based module cannot access \`system\`. There are no rules such as “this module must not call that module”. |
| 5. Distributed protocol checking | **Missing** | The language has no concurrency or communication between programs. |
| 6. Checking in milliseconds | Partial | The self-hosted checker takes 14 ms for 44 lines and 99 ms for 345 lines. \`rustc\` takes 1.6–1.7 s. Proving one small example in CI takes 0–3 s, but a verdict after a push takes minutes. |

Measurements were made on 2026-12-24: the checker and \`rustc\` on the owner's Windows PC; proofs in CI.

## Decision and implementation plan

Adopt only changes that do not increase the language. Use the same measure as ADR-007: following Wirth, add only what a task requires.

1. **First, item 2.** A green proof that says nothing is worse than no proof. For each function with \`requires\`, the active proof runner requires a \`witness_<function>\` whose body is one direct call with concrete values. Rattle must prove the call, which checks all requirements together. Missing, unsupported, or unproved evidence is “not checked”, not “proved”.
2. **Next, item 1.** Show the counterexample from the Rattle log to the agent in one line beside the hint: the function, condition, and values that make it false.
3. **Keep item 6 as is.** The checker stays immediate; use \`rustc\` daily and Rattle only when a proof is needed.
4. **Implemented item 4 at repository level.** Direct module dependency boundaries are declared in a small policy, and CI fails on forbidden or unclassified imports. This does not add Anu syntax or claim function-level analysis.
5. **Defer item 3 until a task requires it.** Do not introduce syntax for resources.
6. **Reject item 5.** Parallelism conflicts with the small core. If needed, it requires a separate owner decision.

## Consequences

- The language does not grow: items 1, 2, and 4 change repository checks and output, not the grammar.
- A proved witness demonstrates one concrete call satisfying all requirements together; it is not a proof of all program behavior or of the Anu compiler.

## Verification

Item 2 is implemented when \`contradictory_requires\` receives “not checked”, while existing satisfiable examples with requirements remain “proved”; a missing witness must block a \`prove\` expectation. The current runner prints counterexamples in the CI log and GitHub Actions step summary; displaying the result beside a compiler hint remains open.

## Historical implementation (removed)

**Item 2 (2026-12-24, \`6fa33ac8\`).** The former Python proof translator searched for a witness for every function with requirements; without one, CI reported “not checked”. \`contradiction\` was “not checked”, while honest examples remained “proved”. The translator and its workflow have been removed.

Limitations: witnesses are searched for numbers, \`bool\`, struct fields, comparisons, \`+ - *\`, \`&&\`, and \`||\`. A witness cannot be found for requirements about arrays or calls, so the verdict is “not checked” even when the requirements are honest. Handwritten Rattle examples that are not translated from the core are not checked this way.

**Item 1 (2026-12-24, \`624d9d2f\`).** The former Python report helper extracted the function, source line, goal name, and values from a Rattle log. CI wrote the result to the job summary and a “Counterexamples” notice, visible with \`gh run view\`:

    no_precondition: divide, lib.rt:5 \`return a / b;\` (nonzero_div-result): false when b = 0, a = 0

Limitations: Rattle does not report values for loops, and the output says so. This line is not accompanied by a hint like rustc's compiler errors. The log format is based on the fork release; another release may use a different format.

**Current implementation (2026-12-27).** \`scripts/run-rattle-proofs.sh\` extracts the failing function, source condition, proof goal, and values for each expected rejection. It prints one \`RATTLE-COUNTEREXAMPLE\` line in the CI log and writes source-linked proof counts and counterexample details to the GitHub Actions step summary. If Rattle reports no values, the summary marks them unavailable; it does not invent a witness. A regression script checks links, Markdown escaping, and missing values.

**Current item 2 implementation (2026-12-27).** Each function with \`requires\` needs a direct-call \`witness_<function>\` in its source. The runner accepts only a witness body containing that one call, then requires Rattle to prove it. The \`contradictory_requires\` case is explicitly \`not_checked\` because Rattle cannot prove its witness call against both requirements; \`unsupported_witness\` is \`not_checked\` because no witness is supplied. The regression script also blocks a missing witness and a named function that does not call its target.

**Item 4 implementation (2026-12-27).** The previous deferral is superseded for direct module dependencies: \`architecture/module-dependencies.policy\` classifies allowed and forbidden module edges, and \`scripts/check-module-boundaries.sh\` rejects denied or unclassified imports in first-party Anu files. Fixtures and CI cover allowed, forbidden, and unclassified cases. The checker recognizes only the documented one-line import and external module declarations; it does not inspect function calls or provide a compiler-enforced or whole-program guarantee.
