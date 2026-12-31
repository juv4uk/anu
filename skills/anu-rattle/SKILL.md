---
name: anu-rattle
description: Work on Anu with Rattle as the teacher: before changing a rule of the language or a function of lib/, write a small Anu example with assert!, take Rattle's verdict (proof or counterexample), then fix.
---

# Rattle is the teacher

It is fine-tuning, except that the weights are the rules of the language and we change them by hand.

1. **Example.** A small Anu program with the property as `assert!`: at the start of a function what it
   requires, before `return` what it promises. It goes to `tests/verification/<name>/core.anu`, with
   `expected` beside it: `prove` or `reject`.
2. **Judge.** The pinned Rattle proves the property or shows numbers that break it. Linux only (WSL or CI).
3. **Loss.** The number of cases where the verdict differs from `expected`.
4. **Step.** Lower it: fix the code, the language or a wrong expectation, and say which.

## Example

The two requirements keep the sum far below the end of `u64`; the promise follows from them.

```anu
fn add(a: u64, b: u64) -> u64 {
    assert!(a < 4294967296);
    assert!(b < 4294967296);
    let r = a + b;
    assert!(a <= r);
    return r;
}

fn main() {
    println!("{}", add(4294967295, 4294967295));
}
```

```prints
8589934590
```

`bash scripts/run-anu-proofs.sh` does this for every `core.anu`, and CI runs it. It gives Rattle the same
program with each function marked `#[total]` (Rattle proves no other), the opening `assert!`s as `requires`,
and the `assert!`s before the last `return name;` as `ensures`. `main` is not proved. What Rattle cannot
judge yet (loops, arrays in a struct, requirements nothing meets) is listed with the reason in
`tests/verification/anu-not-judged`.

## Do not

- Do not weaken an `assert!` only to get a pass.
- Do not count as proved what Rattle could not judge: keep it listed with the reason.
- Do not say the compiler is proved. What is proved is the small program.

Ideal proof is not the goal. The same rule, for people: [AI-QUICKSTART](../../docs/AI-QUICKSTART.md#rattle-is-the-teacher).
