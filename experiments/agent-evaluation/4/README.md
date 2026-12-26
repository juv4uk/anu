<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

# Measurement 4: are compiler diagnostics sufficient? (2026-12-24)

[Ukrainian version](README.uk.md)

A fresh, weaker Haiku agent received eight programs with intentional errors
([with-errors](with-errors)) and one command that checks, builds, and runs a
program. It was not allowed to read the language description (\`--opys\`) or the
repository. Each attempt was recorded; the final programs were checked against
expected output separately.

| Program | Injected problem | Attempts | Result |
|---|---|---:|---|
| p1 | \`for\`, \`*=\` | 3 | yes |
| p2 | missing \`;\`, \`as\` | 3 | yes |
| p3 | \`.len()\` method, expression without \`return\` | 3 | yes |
| p4 | mismatched types, missing \`mut\` | 3 | yes |
| p5 | \`u32\` index, two simultaneous borrows | 5 | yes |
| p6 | \`enum\`, \`match\`, \`loop\` | 6 | yes |
| p7 | \`String\`, string methods | 6 | **no**: prints numbers instead of \`cba\` |
| p8 | array out of bounds | 2 | yes |

The agent fixed seven of eight programs. The corrected programs are in
[corrected](corrected).

## Where the diagnostics were insufficient

1. **Strings and text output.** \`String::from("abc")\` produced only a generic
   “not allowed here” message. It did not say that string values are absent,
   or suggest the \`*b"abc"\` byte-string form and \`write_stdout\`. The agent did
   not fix p7, even though the language could perform the task.
2. **Borrows.** “Finish the first borrow” did not show how to do it: introduce
   \`let x = ...;\` before the call. The agent guessed this on its own.
3. **Methods.** “Write a function and call f(x)” did not explain that an array's
   length is known from its type.
4. **\`rustc\` noise.** One error was accompanied by dozens of lines about the
   compiler's own libraries.
5. **Panic locations.** The panic referred to the temporary \`main.rs\`, not the
   program file, although the line number was correct.

Core restrictions (\`for\`, \`*=\`, \`as\`, \`enum\`, \`match\`, \`loop\`, missing
semicolons, and expressions without \`return\`) were fixed from the diagnostics.

## Limitations

One agent, one run per program. The programs were written for known errors,
and the agent already knew Rust.

## Repeating p7 after improving the hints

The hints were corrected the same day (\`3f93b16d\`). Another fresh Haiku agent
received the same broken p7 and fixed it in **five attempts**, producing
\`cba\`. The useful hints explained the \`*b\` byte-string literal and
\`systema::write_stdout\`. See [corrected/p7.rt](corrected/p7.rt), the final
program from this run.

The agent said it had guessed the buffer form (\`[0; 65536]\`), the meaning of
\`n\` in \`write_stdout\`, and indexing because the diagnostics did not explain
them. This is one run, not proof that the hint always works.
