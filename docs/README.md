# Documentation

[Ukrainian version](README.uk.md)

- [CORE.md](CORE.md) is the canonical English guide to the language core and compiler implementation; its complete Ukrainian counterpart is [CORE.uk.md](CORE.uk.md).
- [reference/](reference/) contains the paired English and Ukrainian language reference.
- [GUARANTEES.md](GUARANTEES.md) explains the trust boundary.
- [COMPARISON.md](COMPARISON.md) compares Anu and Rattle.
- [SELF-HOSTING.md](SELF-HOSTING.md) records the compiler's reproducible self-build.
- [reports/](reports/) contains implementation reports such as the fractions summary.
- [decisions/](decisions/) contains architectural decision records; each maintained ADR has an English original and a complete \`.uk.md\` translation.
- [LANGUAGE-POLICY.md](LANGUAGE-POLICY.md) defines the repository's English-first documentation rules.

## Document exceptions

These files are intentionally not ordinary English/ Ukrainian technical-document pairs:

- The root \`LICENSE\` is the sole normative license text. \`LICENSE.uk.md\` is an explanatory Ukrainian companion, not a translated or replacement license.
- \`generated/README.md\` is generated documentation for a compiler snapshot. Change its generator or source input rather than hand-editing or translating the generated output.
- \`experiments/agent-evaluation/description.md\` and \`tasks.md\`, plus the corresponding files under \`experiments/agent-evaluation/2/\`, are frozen Ukrainian inputs used in historical agent measurements. They remain unchanged so the original experiments can be reproduced.
