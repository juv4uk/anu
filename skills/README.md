# Skills

What an agent reads before working with Anu. Each folder is one skill in the
[Agent Skills](https://agentskills.io/specification) form: a short `SKILL.md`, and `references/` read only
when needed.

| Skill | Read it to |
|---|---|
| [anu](anu/SKILL.md) | write and run Anu programs |
| [anu-physics](anu-physics/SKILL.md) | compute gravity, exact time and places in the sky |
| [anu-compiler](anu-compiler/SKILL.md) | change the compiler |
| [anu-rattle](anu-rattle/SKILL.md) | prove or refute a property before changing a rule or `lib/` |

The full truth about the language is [the report](../docs/reference/language.md); a skill holds only what
saves an agent a failed run.

## A skill must not lie

`tests/skills.rs` runs every example. Write ```` ```anu ```` and after it either ```` ```prints ````
(the exact output) or ```` ```says ```` (a part of what the refused or stopped program says). A lone
```` ```anu ```` block fails the test. When the compiler changes, `cargo test --test skills` shows what to
rewrite.
