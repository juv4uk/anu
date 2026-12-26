<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

# Run 3: a harder task using language features (2026-12-24)

[Ukrainian version](README.uk.md)

A new subagent learned the language only from `core_check.py --opys`. The task was to find the shortest path through a maze up to 100×100, using a custom queue module, a procedure parameter, `&mut`, `assert!`, `read_stdin`, and `write_stdout`.

| Measure | Result |
|---|---:|
| Attempts before a correct program | 1 |
| Checker refusals and compiler errors | 0 |
| Independent judge ([judge.py](judge.py)) | 211 of 211 mazes |
| Our checker (`09-perevirnyk.rt`) | accepted |
| Second compiler, Rattle | compiled and returned the correct answer for the 3×3 example |

Program: [labirynt.rt](labirynt.rt), exactly as written by the agent.

## What the language description lacked, according to the agent

- Whether `const` and `pub const` are allowed in a module and can be used as an array length.
- An example of a stateful module: a `pub struct` with private fields and a constructor.
- Whether output order is preserved between `println!` and `write_stdout`.

The language also lacks `break` and closures, so state must be passed through parameters. Arrays have fixed lengths and no generics.

## Limitations

The agent already knows Rust, so this measurement does not show that the description is sufficient for someone who does not know Rust. No checker or compiler errors occurred, so this run says nothing about the usefulness of error messages. Testing that would require giving the agent programs with errors.
