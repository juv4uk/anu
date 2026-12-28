# Documentation

[Ukrainian version](README.uk.md)

- [CORE.md](CORE.md) is the canonical English guide to the language core and compiler implementation; its complete Ukrainian counterpart is [CORE.uk.md](CORE.uk.md).
- [WINDOWS-DEVELOPMENT.md](WINDOWS-DEVELOPMENT.md) is the primary native Windows development guide, with [its Ukrainian counterpart](WINDOWS-DEVELOPMENT.uk.md).
- [reference/](reference/) contains the paired English and Ukrainian language reference.
- [GUARANTEES.md](GUARANTEES.md) explains the trust boundary.
- [COMPARISON.md](COMPARISON.md) compares Anu and Rattle.
- [SELF-HOSTING.md](SELF-HOSTING.md) records the compiler's reproducible self-build.
- [reports/](reports/) contains implementation reports such as the fractions summary.
- [decisions/](decisions/) contains architectural decision records; each maintained ADR has an English original and a complete \`.uk.md\` translation.
- [LANGUAGE-POLICY.md](LANGUAGE-POLICY.md) defines the repository's English-first documentation rules.

## Document exceptions

These files are intentional exceptions to the standard English/Ukrainian documentation-pair rule:

- The root \`LICENSE\` is the sole normative license text. \`LICENSE.uk.md\` is an explanatory Ukrainian companion, not a translated or replacement license.
- \`generated/README.md\` is generated documentation for a compiler snapshot. Change its generator or source input rather than hand-editing or translating the generated output.
- \`experiments/agent-evaluation/description.md\` and \`tasks.md\`, plus the corresponding files under \`experiments/agent-evaluation/2/\`, are frozen Ukrainian prompts used in historical agent measurements. Preserve them verbatim so the original experiments can be reproduced.
- \`experiments/agent-evaluation/2/t5.txt\` is the agent's original Ukrainian response to task t5. Preserve it verbatim as experimental evidence, not as current project documentation.
