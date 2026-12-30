---
name: anu
description: Write, run and fix Anu programs (.anu files). Use before writing Anu code, and when the compiler refuses a program or a program stops.
---

# Writing Anu

Anu looks like Rust and is only a part of it. Do not write Rust from habit.

## The loop

1. `anu check program.anu` until it says nothing.
2. `anu run program.anu` to try it, `anu build program.anu out` to keep it.
3. A refusal names line and byte column. If the words do not say what to write, search
   [references/errors.md](references/errors.md).

## A program

```anu
struct Sum {
    value: u64,
}

fn add(s: &mut Sum, n: u32) {
    s.value += u64::from(n);
}

fn main() {
    let numbers: [u32; 3] = [4u32, 5u32, 6u32];
    let mut s = Sum { value: 0u64 };
    let mut i: usize = 0usize;
    while i < 3usize {
        add(&mut s, numbers[i]);
        i += 1usize;
    }
    println!("sum = {}", s.value);
}
```
```prints
sum = 15
```

## Unlike Rust

- A number without a suffix is an exact fraction, not an integer. Write `7u32` for an integer.

```anu
fn main() {
    println!("{} {}", 1 / 3 + 1 / 6, 7u32 / 2u32);
}
```
```prints
1/2 3
```

- There is no `for`, `break`, `continue`, `match`, `enum`, `impl`, method, tuple, slice, closure,
  generic, float or string variable. Loop with `while` and a flag.
- A function gives its value with `return value;`. A last line without `;` is refused.
- Change a value with `=`, `+=`, `-=` only. No `*=`, `/=`, no bit operators.
- No `as`. Convert with `u64::from(x)` to a wider type, and with `system::` functions such as
  `i32_from_i64` to a narrower one (section 5 of the report).
- Output is `println!` (or `system::write_stdout` for bytes). There is no `print!`.
- One name per `use`: `use crate::time::Time;`. No `{A, B}`.
- A struct that is not `Copy` goes to a function as `&S`; `&` needs a named value, so bind a literal or a
  result with `let` first.
- Overflow and a wrong index stop the program. Nothing wraps.

## Where more is

| Need | Read |
|---|---|
| all types, borrowing, modules, input | [the report](../../docs/reference/language.md) |
| exact fractions | they are the default; `examples/README.md` lists the programs |
| fixed point, random numbers, SI constants | `lib/fixed.anu`, `lib/random.anu`, `lib/si.anu` |
| several cores, the graphics card | report, "Running on several cores": `system::parallel_map`, `parallel_each`, `gpu_map` |
| integers of 1 to 63 bits | report, section 2: `mod bits_u12;` |
