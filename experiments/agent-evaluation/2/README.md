# Second measurement: a fresh agent given only \`--opys\` (2026-12-23)

[Ukrainian version](README.uk.md)

The agent read only [description.md](description.md), the output of \`core.sh --opys\` at that time, and [tasks.md](tasks.md). It did not compile the programs or see the expected answers (\`in*\`, \`out*\`).

- t1, t2, t3, t4, and t6 compiled and produced the correct answer on the **first attempt**: five of five.
- For t5 (printing text), the agent correctly identified that the core could not do this and did not invent a workaround ([t5.txt](t5.txt)). The linked file is the agent's original Ukrainian response, preserved verbatim as measurement evidence.
- The agent identified nine omissions in the description. They were checked by execution and added to the [language reference](../../docs/reference/language.md), with regression cases in [tests/semantics](../../tests/semantics).

**Limitations:** the agent knew Rust; this was one run with six small tasks.

The Ukrainian \`description.md\` and \`tasks.md\` files are preserved verbatim as frozen experiment inputs so the original measurement remains reproducible.
