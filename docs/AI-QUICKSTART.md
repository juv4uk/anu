# Anu quickstart for AI agents

[Ukrainian version](AI-QUICKSTART.uk.md)

Use this page for the first steps. The [language reference](reference/language.md)
describes behavior. `language/grammar.ebnf` formalizes only the shared Rattle core,
not every form accepted by the compiler; use the reference and passing fixtures for
the additional forms. If documentation and the compiler disagree, report the
mismatch instead of guessing.

Windows x86-64 with PowerShell is the primary local workflow; WSL is not needed for
ordinary development. See the [Windows development guide](WINDOWS-DEVELOPMENT.md)
for prerequisites and the full native build/test commands.

## First run

From the repository root:

```powershell
cargo run -- help
cargo run -- check tests/core/03-control.anu
cargo run -- run tests/core/03-control.anu
```

The checked example prints `120 5`. Read its source before writing a new program.
Keep Anu source files named with the `.anu` extension.

For a one-off program, pass `-` as the source and pipe the program through stdin:

```powershell
@'
fn main() {
    let value = 0.1 + 0.2;
    println!("{}", value);
}
'@ | cargo run -- check -
@'
fn main() {
    let value = 0.1 + 0.2;
    println!("{}", value);
}
'@ | cargo run -- run -
```

The first command prints `ok`; the second prints `3/10`. `run -` consumes stdin as
source, so the generated program receives end-of-file on stdin. Use a `.anu` file
when the program itself needs stdin or when you want to keep the source.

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
2. Write the smallest complete `.anu` program that meets the task; use stdin with
   `-` for a disposable one-off program.
3. Run `cargo run -- check path/to/program.anu` or `cargo run -- check -` before
   relying on the result.
4. Run `cargo run -- run path/to/program.anu` or `cargo run -- run -` and compare
   its output with an independently stated expected result.
5. If a form is rejected, use the diagnostic, reference, and passing fixtures to
   find a supported form; do not infer support from Rust or from the EBNF alone.

The compiler emits native code and `anu run` is not a sandbox. Run only code you
trust. See [guarantees and limits](GUARANTEES.md) before treating a passing check as
a correctness or safety proof.

## Rattle is the teacher

Every agent working on Anu works in this loop. It is fine-tuning, except that the weights are the rules of
the language and we change them by hand.

1. **Example.** Before changing a rule of the language or a function of `lib/`, write a small Anu program
   with the property as `assert!`: at the start of a function what it requires, before `return` what it
   promises. Put it in `tests/verification/<name>/core.anu` with `expected` (`prove` or `reject`).
2. **Judge.** Give it to the pinned Rattle. It either proves the property or shows numbers that break it.
3. **Loss.** Count the cases where Rattle's verdict differs from what was expected.
4. **Step.** Lower that count: fix the code, the language, or a wrong expectation, and say which. Never
   weaken an `assert!` only to get a pass.

`bash scripts/run-anu-proofs.sh` does this for every `core.anu`, and CI runs it. It gives Rattle the same
program with each function marked `#[total]` (Rattle proves no other), the opening `assert!`s as `requires`,
and the `assert!`s before the last `return name;` as `ensures`. `main` is not proved. What Rattle cannot
judge yet (loops, arrays in a struct, requirements nothing meets) is listed with the reason in
`tests/verification/anu-not-judged`.

Ideal proof is not the goal. A case Rattle cannot judge yet stays listed with the reason; it is not counted
as proved. What is proved is the small program, not the Anu compiler. Rattle runs on Linux only (WSL or CI).
