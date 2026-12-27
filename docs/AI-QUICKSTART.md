# Anu quickstart for AI agents

[Ukrainian version](AI-QUICKSTART.uk.md)

Use this page for the first steps. The [language reference](reference/language.md)
defines behavior; `language/grammar.ebnf` defines syntax. If documentation and the
compiler disagree, report the mismatch instead of guessing.

## First run

From the repository root:

```sh
cargo run -- help
cargo run -- check tests/core/03-control.ану
cargo run -- run tests/core/03-control.ану
```

The checked example prints `120 5`. Read its source before writing a new program.
Keep Anu source files named with the `.anu` extension.

## Rules to remember

- Start with `fn main() { ... }`. Statements end with `;`.
- Use `let name: u32 = 0;` for a fixed-width integer, and `let mut` when it changes.
- Unsuffixed numbers are exact rational values in the standard CLI; use an explicit
  integer type or suffix when fixed-width integer behavior is intended.
- Use `if` and `while`. There is no `for`, `break`, or `continue` in the core.
- `if` is a statement, not an expression. Return values with an explicit `return`.
- Use fixed-length arrays such as `[u32; 4]`; their length is known at compile time.
- Do not assume Rust APIs, casts, library items, or syntax are available. Check the
  reference and nearby passing fixtures first.
- Treat `not yet supported` as a clear boundary. Do not silently rewrite the task
  with a different meaning.

## Work loop

1. Read the relevant section of the language reference and one nearby passing test.
2. Write the smallest complete `.ану` program that meets the task.
3. Run `cargo run -- check path/to/program.ану` before relying on the result.
4. Run `cargo run -- run path/to/program.ану` and compare its output with an
   independently stated expected result.
5. If a form is rejected, use the diagnostic and grammar to find a supported form;
   do not infer support from Rust or from the specification alone.

The compiler emits native code and `anu run` is not a sandbox. Run only code you
trust. See [guarantees and limits](GUARANTEES.md) before treating a passing check as
a correctness or safety proof.
