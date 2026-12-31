# What the compiler says, and what to write

Search this page for a few words of the message. Every program here is run by `tests/skills.rs`.

## A general syntax error

```anu
fn value() -> u32 {
    let result = ;
    return result;
}
fn main() {}
```
```says
hint: use `let name = value;`, write branches as `if condition { ... }`, and return values with `return value;`
```

## `requires` and `ensures` are not Anu syntax

Put the condition in the function body instead:

```anu
fn f(x: u32) requires x > 0 { x }
fn main() {}
```
```says
hint: put `assert!(condition);` at the start of the function body
```

```anu
fn f(x: u32) -> u32 ensures { result = x } { x }
fn main() {}
```
```says
hint: put `assert!(condition);` before `return value;`
```

## `for` loops are not supported

```anu
fn main() {
    for i in 0..3 {
    }
}
```
```says
use `while` with an explicit index and condition
```

## `break` and `continue` are not supported

```anu
fn main() {
    while true {
        break;
    }
}
```
```says
use the `while` condition and a flag to stop early
```

## A last line without `return`

```anu
fn one() -> u32 {
    1u32
}
fn main() {
    println!("{}", one());
}
```
```says
a function gives its value with `return value;`
```

## `*=` or `/=`

```anu
fn main() {
    let mut x: u32 = 2u32;
    x *= 3u32;
}
```
```says
only `+=` and `-=` combine with `=`
```

## `type mismatch` at an `as`

Write `i32_from_i64(a)` with `use system::i32_from_i64;`.

```anu
fn main() {
    let a: i64 = 4i64;
    let b: i32 = a as i32;
}
```
```says
type mismatch, line 3
```

## `unknown name` at `&S { .. }` or `&f()`

The words speak of `let` inside braces. The cause is `&` on a value that has no name: bind it first.

```anu
struct S {
    a: u32,
}
fn read(s: &S) -> u32 {
    return s.a;
}
fn main() {
    println!("{}", read(&S { a: 1u32 }));
}
```
```says
unknown name, line 8
```

## `borrowed twice in one call`

```anu
struct S {
    a: u32,
}
fn add(s: &mut S, x: u32) {
    s.a += x;
}
fn main() {
    let mut s = S { a: 1u32 };
    add(&mut s, s.a);
}
```
```says
put the value in a `let` first
```

## `not yet supported` at a parameter `s: S`

A struct goes by value only when it is `Copy`. Write `s: &S`, or put `#[derive(Clone, Copy)]` above it.

```anu
struct S {
    a: u32,
}
fn read(s: S) -> u32 {
    return s.a;
}
fn main() {
}
```
```says
not yet supported, line 4, byte column ...
unsupported: struct or array parameter by value (only Copy structs may be passed by value)
hint: write `name: &S` (or `&mut S`) or put `#[derive(Clone, Copy)]` above the struct
```

## `not yet supported` at `use a::{B, C}`

```anu
mod time;
use crate::time::{Time, Utc};
fn main() {
}
```
```says
not yet supported, line 2
```

## `print!` is not supported

```anu
fn main() {
    print!("a");
}
```
```says
unsupported syntax: `print!` is not supported
hint: use `println!` for a newline, or `system::write_stdout` to write bytes without one
```

## `expected type: i32` ... `found type: array` at a `const` array

A constant array is read by index; it cannot be copied into a variable.

```anu
const A: [i32; 2] = [1i32, 2i32];
fn main() {
    let a: [i32; 2] = A;
}
```
```says
found type:
array
```

## The program stops: `add overflow`, `index out of bounds`

Choose a wider type, or check the index.

```anu
fn main() {
    let a: u32 = 4000000000u32;
    println!("{}", a + a);
}
```
```says
panicked: add overflow
```
