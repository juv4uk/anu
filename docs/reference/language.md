# Report of the Anu language

[Ukrainian version](language.uk.md)
Anu uses a small subset of Rust syntax, with its meaning defined by this report.
Default rational arithmetic intentionally differs from Rust. `../../language/grammar.ebnf`
defines the shared Rattle core, not every form accepted by the Anu compiler. This
report and the executable `tests/core/` fixtures document compiler-supported forms
outside that subset. A complete EBNF for all compiler-supported syntax is not
maintained yet.

## 1. Program

A program consists of constants, structs, functions, modules and `use`.
Execution starts at `fn main()` with no parameters and no result. Comments: `//` and `/* */`; no `/*` inside `/* */`. A string `"..."` is not
continued with `\` at the end of a line.

A name is a letter or `_`, then letters, digits, `_`. Rust keywords are not
names. Numbers are decimal only; `_` may separate digits: `1_000` and `1_000.25`.
There is no `0x..` in the core. A decimal point requires digits on both sides.

## 2. Types

| Type | Values |
|---|---|
| `i8 i16 i32 i64 isize` | signed integers |
| `u8 u16 u32 u64 usize` | unsigned integers |
| `Fraction` | exact rational values; available when the program uses rational values |
| `bool` | `true`, `false` |
| `[T; N]` | N values of type T; N is known at compile time |
| struct name | the fields of the struct |
| `&T`, `&mut T` | borrow: read; read and change |
| `fn(A, B) -> R` | a function as a value |

The current compiler supports at most 22 struct declarations after module
expansion. Declarations from imported modules count toward this implementation
limit; the standard CLI injects the `Fraction` module, whose six structs use part
of the same capacity, so a program has 16 of its own. Additional declarations are rejected with a diagnostic.

Other widths, 1 to 63 bits, come from a module: `mod bits_u12;`, `mod bits_i1;`.
The type `u12` is stored in a `u16`, and a value outside its range stops the
program; the operations are `u12_add`, `u12_sub`, `u12_mul`, `u12_div`,
`u12_rem`, while `u12_new` and `u12_get` create and read (see example
13-narrow-types.anu).

A packed array is `mod packed_u12x8;`: 8 numbers of 12 bits in 12 bytes, with
`u12x8_new`, `u12x8_get`, `u12x8_set` (see example 14-packed-array.anu). It saves
memory, and each operation costs more than with an ordinary array.

A rational value is always kept in lowest terms: after every operation the numerator and
the denominator are divided by their greatest common divisor, so `6 / 8` prints `3/4`.

An unsuffixed number is an exact rational value by default. `1` is `1/1`,
`1/3` is one third, and `0.125` is exactly `1/8`; no floating-point rounding
is used. No `mod fraction;` import is needed for these values. The current
implementation grows magnitudes dynamically and is limited by available process
memory. It has no fixed bit-width ceiling; failure to obtain more memory stops
the program.

Use a suffix or an explicit type when an operation must use a fixed-width
integer: `5u32`, `let x: u64 = 5;`. Integer-only operations keep their declared
integer type and its checked range. When a built-in typed integer is combined with a
rational value, the integer is treated as an exact value with denominator 1.
This holds in `+ - * /` and in comparisons, on either side: `1 / i` with `i: usize` is an exact
fraction. A number written with a point is rational even beside an integer: `n * 0.5`. A `let`
or an argument does not convert by itself: write `0 + i` there.

`b'a'` is one ASCII character as a `u8` number (`b'\n'`, `b'\''`, `b'\x41'`).
Write `c == b'('`, not `c == 40`. There is no character type. Escapes in `b'x'`:
`\n \t \r \0 \\ \' \" \x41`.

`b"abc"` is a `&[u8; 3]`: element `b"abc"[1]`, a copy of the array `*b"abc"`.
Arrays of `bool` and arrays of arrays are copied too. An array may be a struct field.

A fixed array must have from 1 through 1,048,576 elements. A parameter `t: &[T]`
or `t: &mut [T]` accepts any supported length, `T` a number, `bool` or a struct:
`system::len(t)` is its length, `t[i]` is checked against it. Give it
`&a`, `&mut a`, `b"..."`, or pass the parameter on. Such an array is only borrowed:
it is not stored, copied or returned. `len(&a)` works on an array of known length too.

## 3. Values and borrows

`let` names a value; only `let mut` may be changed. A second `let` with the same
name makes a new value.

Numbers, `bool` and arrays of numbers are copied: changing the copy does not
change the original. A fresh array of zeros: `[0u8; 262144]`.

A struct without `Copy` is moved: the old name can no longer be used. With
`#[derive(Clone, Copy)]` the struct is copied.

`&mut x` lets a function change `x`. A field or element through a borrow is
written without `*`: `s.v`, `a[i]`. While a value is borrowed as `&mut` in a
call, it cannot be read in another argument: instead of `f(&mut s, s.a)` write
`let x = s.a;` first. A parameter `s: &mut S` may be passed on (`f(s)`) and stays
usable after the call. While a mutable borrow exists there can be no other borrow
of the same value; a violation is rejected at compile time (`borrowed twice in one
call`). Fields side by side are apart: `f(&mut s.a, &s.b)` is allowed, two elements
of one array are not. A reference passed on whole lets later arguments read through it:
`f(s, s.a)` with `s: &mut S`.

The bounds of an integer type have their names, as in Rust: `u32::MAX`, `i64::MIN`, also as the value of a `const`. A `const` takes one number
or such a bound: it does not compute `a * b` or copy another `const`. A `fn` does that.

### Real: pi, e and a known error

`Real` is a number that keeps `pi` and `e` as names and knows how far from the truth it may be. It needs
no `mod` or `use`. `real_of(q)` makes one from a rational, `real_pi()` and `real_e()` are the names, and
`real_about(q, bound)` is a measured value. `+ - * /` and unary `-` work on two `Real` values, and
`println!` prints them, `2/3 pi` or `1/1000000 (within 10^-11)`.

Sums, and products and quotients by plain numbers, are exact. A product or quotient of two names or of
inexact values is computed with ratios, and the program says so once for that chain of values, and again
when the error passes one part in 10^9 of the value: `warning, line 10: precision lost, ...`, with what to
change. The warnings go to standard output. `== != < > <= >=` answer only when the answer is known: exact values always, inexact ones when they
are further apart than their errors. Otherwise the program stops and names the line.
`real_apart(a, b)` asks first. `+=` and `-=` do not take `Real`. Only a program that says these names gets their code.
Every refusal, warning and stop says what to do: a `hint:` or `do:` line. The line beginning
`Wirth would say:` is ours, written in his spirit; it is not a quotation.

## 4. Operators

From weakest: `||`; `&&`; comparisons `== != < > <= >=` (no chains); `+ -`;
`* / %`; unary `- ! * & &mut`. `||` and `&&` do not evaluate the right side when
the answer is already known. On rational values, `+ - * /` are exact and `/`
does not truncate: `1 / 2 == 1/2`. `%` is available only for explicitly typed
integers. Integer division drops the fraction toward zero:
`-7i32 / 2i32 == -3i32`, `-7i32 % 2i32 == -1i32`.

Under the specified rational semantics, division by zero is an error. Rational
magnitudes grow dynamically and are limited by available process memory; failure
to obtain more memory stops the program. Integer overflow and an index out of
bounds **stop the program** with an explanation. Nothing is silently replaced. The same holds
for `-x` and `x / -1` on the smallest signed integer. An integer that does not
fit its type, and overflow in a `const`, do not compile.

The standard `anu` CLI appends `lib/fraction.anu` as an internal module before
compiling a program. Unsuffixed integer and decimal literals, arithmetic,
comparisons, and `println!` use exact rational values; explicitly typed or
suffixed integers keep fixed-width integer behavior. Magnitudes use dynamically
growing base-4096 `u12` limbs, with no fixed bit-width limit. They do not use
floating-point arithmetic. The CLI limits source files to 393216 bytes, but
computed values may grow beyond that input size. On Linux x86-64, the allocator
checks whether the kernel granted a requested `brk` increase and stops if it did
not; memory limits, overcommit, and OOM termination remain operating-system
behavior. On Linux x86-64, a regression test sets the data-segment limit to zero
and checks exit status 101 with `panicked: assertion failed` when the allocator
cannot grow the heap. The self-hosted compiler receives this module through the
standard CLI; a standalone bootstrap compiler does not inject it by itself.

The operating system sets the process stack limit; Anu does not define its size
or detect exhaustion. The operating system may terminate a program that exceeds
the limit, but Anu does not promise a signal or a diagnostic. On Linux x86-64,
`anu run` returns exit status 1 when the child terminates by signal. A regression
test checks unsuccessful termination with a 256 KiB stack; it does not prescribe
the operating system's signal or message. When the operating system stops a
program, `anu run` says so on stderr; on Windows a full stack prints
`program stopped: stack overflow`. A built executable started directly prints
nothing of its own.

A program stopped by a run-time check prints `panicked:`, the reason and the line
on standard error (`panicked: add overflow, line 3`) and ends with code 101. An
index out of range also says the index and the length:
`panicked: index out of bounds, line 2, index 7, length 4`.
When a run-time check fails inside a file module, `anu run` also prints that
module's path and original line on the next line, such as `in path/helper.anu,
line 2`. A built executable started directly does not have this source-path
mapping.

## 5. Converting numbers

`T::from(x)`: only into a type that holds every value of `x`.

| from | to |
|---|---|
| `u8` | `u16 u32 u64 usize i16 i32 i64 isize` |
| `u16` | `u32 u64 usize i32 i64` |
| `u32` | `u64 i64` |
| `i8 i16` | wider signed, also `isize` |
| `i32` | `i64` |
| `bool` | number types (`false` is 0, `true` is 1) |

`u32` to `usize` and `usize` to `u64` do not convert with `from` (for `u32` and
`usize` there are functions in `system`, section 8). Narrowing and sign change are
rejected. There is no `as` in the core, because it silently truncates:
`300 as u8` gives 44.

## 6. Statements

- `let [mut] x [: T] = e;`
- `x = e;`, `x += e;`, `x -= e;` - into a variable, field, array element or `*x`.
- `f(a, b);` - a call.
- `if cond { } else if cond { } else { }`
- `while cond { }` - the only loop. The only way out is through its condition
  (use a flag); there is no `break` or `continue`.
- `return e;` - the only way to return a value; `return;` leaves a function
  without `->`. A function with `->` that can end without `return` does not compile.
- `assert!(cond);` or `assert!(cond, "message");` - the condition must be true
  here. If not, the program stops with `assertion failed` or the supplied message.
  `check` also recognizes one narrow entry contract: a first statement of the form
  `assert!(x >= low && x <= high);` in a one-parameter function. A direct call with
  a nonnegative integer literal outside the inclusive bounds is rejected; other
  assertion forms and non-literal arguments are not analyzed, so the runtime
  assertion remains in force. This is not a general interval analysis or a
  refinement-type system.
  Write at the start of a function what it requires, and before `return` what it
  promises. Rattle can prove such an assertion before the program runs. `requires`
  and `ensures` annotations are not Anu syntax; the Rattle proof files under
  `tests/verification/` are not Anu source fixtures.
- `println!("text {x} {}", e);` - prints a line; it always ends it with a newline.
  Braces in the text are written `{{` and `}}`; values go where `{}` or `{name}`
  are. Numbers and `bool` can be printed; a byte prints as a number. Text made of
  bytes is printed by `write_stdout` (section 8).

`if` is a statement, not an expression. A struct literal cannot be written in a
condition. There is no nested `{ }` block inside a procedure; `const` is declared
only at the top level of the file or in `mod`. Recursion is allowed.

The place of `assert!` matters: at the start of a function it is a requirement on
the caller, before the last `return name;` it is a promise to the caller
(`assert!(r > 0); return r;`).

When a checked type mismatch is found, the compiler reports the expected and actual
type names, source line, and byte column. Type checking is partial: other type and
borrow errors may still receive only an unsupported-form diagnostic.

A function should require everything it needs to be safe on its own, not only
with today's caller. Every index `i` into `[T; N]` needs `i < N`, and when `i` is
a struct field, the requirement is about that field:

```rust
pub fn pop(s: &mut Stack) -> u8 {
    assert!(s.len > 0 && s.len <= CAPACITY);   // without the second part items[s.len] is unguarded
    s.len -= 1;
    return s.items[s.len];
}
```

Such `assert!` statements are needed for a proof: the form checker does not require them
in every function, and an out-of-range index still stops the program at run time (section 4).

## 7. Modules

`mod m { pub fn f() {} }` hides everything not marked `pub`. Import a public item
with `use crate::m::f;`; the import is visible only in the module that contains
it. The path always starts at the crate root, including inside another module.
Write `use` at the top level of a module, not inside a function. The automatic
system module keeps its direct form, such as `use system::read_stdin;`.

A module may hold `const` and `pub const`, and a `const` may be an array length.
A typed integer constant may also be an array literal, such as
`const A: [i32; 2] = [1i32, -2i32];`. Its element count must match the declared
length, and every value must fit its element type. Byte-string constants such as
`*b"text"` require `[u8; N]`.
`pub struct S { a: u32 }` shows the type but hides the field `a`: give a `pub fn`
that builds the struct (see example 12-module-state.anu).

`mod numbers;` loads `numbers.anu` from the program's folder first, then from
`lib/`. Use `use crate::numbers::number;` to import a public item. A local file
takes precedence over a file with the same name in `lib/`. A file module cannot
declare nested modules yet. Cyclic module imports are rejected. The standard
CLI expands file modules before it appends the default rational module; this
preserves the source locations used for diagnostics.

The compiler still rejects `mod bits_uN;`, `mod bits_iN;`, and
`mod packed_uNxK;` with `not yet supported`; the CLI does not load files for
these compiler-specific module names. Examples 13 and 14 in `tests/core/`
describe the intended interfaces but are not accepted by the current compiler.

## 8. Input and output

`use system::read_stdin;` - `read_stdin(&mut buf)`, where `buf: [u8; N]` and
`1 <= N <= 1048576`, reads all input up to its capacity and returns the number of
bytes (`usize`). Bigger input stops the program rather than being truncated. The
module is added automatically; do not declare it. Anu has no character or string values:
compare bytes with `b'x'` or take a byte string `b"..."` (its value is a `[u8; N]`
behind `*`).

`use system::read_file;` - `read_file(&path, &mut buf)` reads a NUL-terminated UTF-8
path from a fixed byte array into `buf: [u8; N]`, returning the number of bytes read.
The path array is at most 4096 bytes; `buf` is 1 to 1048576 bytes. An empty file
returns zero. A missing terminator, path or I/O error, or file larger than `buf`
stops the program instead of silently truncating it. Linux x86-64 ELF and Windows
x86-64 PE programs support this intrinsic; Windows converts the UTF-8 path to UTF-16.
The UTF-8 requirement is a caller precondition on Linux: its backend passes path bytes
directly without validating the encoding. Windows and the Rust host reject invalid UTF-8.

`use system::write_file;` - `write_file(&path, &buf, n)` writes the first `n` bytes
of a fixed byte array to a NUL-terminated UTF-8 path and returns `n`. The path array
is at most 4096 bytes; the buffer is 1 to 1048576 bytes, and `n` must not exceed its
length. The file is created or truncated before writing, including when `n` is zero.
Partial writes are retried; a missing terminator, path or I/O error, or out-of-range
length stops the program. If an error happens after writing starts,
partial output may remain; the operation does not roll it back. Linux x86-64 ELF
and Windows x86-64 PE programs support this intrinsic. Successful completion means
the operating system accepted all bytes; it does not promise durable storage.

`use system::read_some;` - `read_some(&mut buf)`, where `buf: [u8; N]` and `N > 0`,
reads at most one chunk and returns the number of bytes (`usize`). It may return
fewer than `N`; process that chunk before calling again because the next call reuses
the buffer. Zero means EOF. Unlike `read_stdin`, it has no total-input-size limit.

`use system::write_stdout;` - `write_stdout(&buf, n)` prints the first `n` bytes
of a fixed byte buffer `[u8; N]` as they are, with no newline; `n` above the buffer
length stops the program. Print text with it: put the bytes into an array and
pass it. A newline is the byte `b'\n'`. Output of `println!` and `write_stdout`
appears in the order of the calls.

`system::write_stderr_byte(byte: u8) -> i32` writes one raw byte to standard error.
It returns `0` when exactly one byte is written and `1` otherwise; it adds no newline.

`system::write_stderr(buf: &[u8; N], n: usize) -> i32` writes the first `n`
raw bytes to standard error without adding a newline. It returns `0` after all bytes
are written and `1` on a write failure; `n` above the buffer length stops the program.
An empty write returns `0`.

`use system::usize_from_u32;` and `use system::u32_from_usize;` convert between
`u32` and `usize`. The first always works; the second stops the program if the
number does not fit. So big tables are kept in `u32` and indexed with `usize`.

On native Linux x86-64, `system::argument_count() -> usize` returns the number of
arguments after the executable name. Windows x86-64 also supports this function and
uses the operating system's command-line parser. `system::argument_byte(i: usize, n: usize) -> u8`
returns byte `n` of argument `i`, or zero when `i` is out of range or `n` reaches the
end of the argument. Linux returns the argument's original bytes; Anu does not decode
them as UTF-8. Windows converts the selected UTF-16 argument to UTF-8 and returns a
byte of that encoding. Other compiler backends do not provide this interface.

## 9. Not yet defined

The order in which arguments are evaluated, and the exact recursion depth the
stack holds. What the compiler does on examples is evidence, not proof.

## 10. What a clean run means

Checked before the run: the form of the program, names and `main` (the form
checker); types and borrows (the compiler). Checked during the run: indexes,
overflow, division by zero and `assert!`, only for the values of that run.

Not checked: that the result is the one you wanted, and that the program ends (a
loop that never ends is not stopped). A passing `assert!` is not a proof; a proof
is a separate step (Rattle, Linux). It covers the procedures, not `main`: the
calls that `main` makes are not proven.

Trusted, not proven: the form checker and the compiler. Test with inputs at the
limits and compare the output with an answer you got another way.

## Running on several cores

`system::parallel_map(f, &mut data)` replaces every element of an array with `f(element)`. `data` is an array of integers or `bool`, and `f` is a function with one parameter and a result of the element type. The result is the number of threads used.

On Windows four threads run, and each takes the next portion of the array when it is free. On Linux one thread does all the work for now.

`f` may only compute. The compiler refuses a function that prints, uses rational numbers, calls a `system::` operation other than an integer conversion or `system::avx2`, or calls through a function value, directly or through the functions it calls. Overflow, division by zero and an out-of-range index stop the program as they do on one core.

`system::parallel_each(f, &input, &mut parts)` is for work that has its own state in every part: it calls `f(i, &input, &mut parts[i])` for every part, on the same threads. `parts` is an array of structures, `input` a structure that all of them read, and `f` is `fn(u32, &S, &mut T)` with no result. What the threads read may not be what they write, so `input` and `parts` must be different variables. `f` may only compute, as above, and the results are those of one core calling `f` for the parts in turn. `examples/zdohad/next.anu` learns nine pieces of the sky so: on an i5-6400 it takes 19 s for 500 pictures against 55 s on one core.

`system::gpu_map(f, &mut data)` does the same on a CUDA graphics card (compute capability 6.1 or newer). `data` is an array of `u32` and `f` is `fn(u32) -> u32`. The result is `true` if the card computed the array, `false` if the processor did, as `parallel_map` does. The values are the same either way. The processor takes over on Linux, with `ANU_FORCE_CPU=1`, without an NVIDIA driver, and when the card cannot finish: an overflow or a division by zero then stops the program as usual.

The card is given its own translation of `f`, so `f` may use only: `u32` and `bool` values, `+ - * / %`, comparisons, `&& || !`, `let`, `=`, `+=`, `-=`, `if`, `while`, `return`, `u32` constants and numbers written with `u32`. It may not call functions, index arrays or use other types; the compiler refuses such a function on every system.

Starting the card costs about a tenth of a second, so it pays off only for heavy work per element. On a GTX 1050 Ti, `examples/gpu/collatz.anu` takes 0.23 s against 3.7 s on four cores of an i5-6400.

`system::gpu_map_read(f, &input, &mut output)` lets the card read a whole array. `input` and `output` are `u32` arrays, `output` as long as `input` or shorter, and `f` is `fn(u32, &[u32; N]) -> u32` with `N` the length of `input`: `output[i]` becomes `f(i, &input)`. A shorter `output` costs less: the card computes and returns only what it holds. The result is `true` or `false` as for `gpu_map`. Inside `f` an element is read as `input[usize_from_u32(e)]` (with `use system::usize_from_u32;`); an index outside the array stops the program. When the card cannot do the work, the processor does it on one thread. On a GTX 1050 Ti, `examples/gpu/dot.anu` (a 512 by 512 matrix product) takes 0.56 s against 6 s on one core of an i5-6400.

Both arrays may also be `i32`, and `f` is then `fn(u32, &[i32; N]) -> i32`: signed values are exact and an overflow stops the program on the card as on the processor. The first call starts the card, which costs about 0.2 s; later calls reuse it and cost a few milliseconds (`examples/gpu/signed.anu`).

A call site remembers the input it sent: later calls send only the 64 KiB pieces that changed, so data that stays the same stays on the card. The results are the same as if everything were sent.

## Libraries for numeric programs

`mod fixed;` gives fixed point in integers: an `i32` holds a number scaled by `ONE` (65536). `mul(a, b)` multiplies two such values; `from_products(sum)` turns an `i64` sum of raw products back into one value; `scale_down` does the same and keeps `i64`; `saturate` takes the nearest `i32`. Rounding is to the nearest value, halves away from zero. A result that does not fit stops the program. Add and subtract with `+` and `-`.

`mod random;` gives repeatable numbers from a seed (L'Ecuyer's combined generator, not for secrets): `seeded(seed)`, `next(&mut r)` in `0 .. RANGE`, and `below(&mut r, n)` without bias.

`mod gravity;` moves up to 16 bodies in space under gravity, in integers only: `empty()`, `add(&mut s, gm, x, y, z, vx, vy, vz)`, `step(&mut s)`, `back(&mut s)`, `same(&a, &b)`, `x_of`, `y_of`, `z_of`, `momentum_x`, `momentum_y`, `momentum_z`. The step is the fourth-order one of Forest, Ruth and Yoshida. A body is given by its GM in length^3 / step^2, its place and speed in millionths of a unit (speed per step); the caller chooses the units. Total momentum never changes and `back` undoes `step` to the last bit; energy is not exact. The product of two GM may be wider than `i64`. See `examples/physics/orbit.anu` and `earth.anu` (the Sun, the Earth and the Moon with their real GM). `seen(&s, eye, of, light)` gives the way to a body where its light left it, and `si::redshifted(picometres, z_millionths)` stretches a wavelength by a redshift. `oblate(&mut s, flat, near, shape)` adds the flattening of one body (its axis is z) as the other feels it; `shape` is 1.5 J2 radius^2. `grain(&mut s, parts)`, before the first body, keeps momentum that many times finer: a short step needs it. `relativity(&mut s, heavy, first, second, light)` makes the pair `first`, `second` pull weaker by `6 GM / (light^2 r)` of the body `heavy`: without it the Moon is 3.5 minutes of arc ahead after a century (`examples/physics/century.anu`).

`mod time;` is exact time in integers: a `Time` is TAI seconds since 1.1.1970 and attoseconds. `now()` is this moment; `posix(&t)` its seconds of UTC since 1970; `from_utc(&u)` and `to_utc(&t)` turn it into a date of UTC and back with its leap seconds (second 60), `terrestrial(&t)` into TT, `gps(&t)` into GPS time, `after` and `between` count with it. The leap seconds are those of the IANA list, which holds until 28.6.2027: `known(&t)`. UTC before 1972 stops the program. See `examples/leap_second.anu`.

`mod constants;` gives irrational constants as ratios of whole numbers: `pi(k)`, `e(k)`, `ln2(k)`, `ln10(k)`, `golden(k)` and `root(n, k)`, the square root of a whole `n` that is not a square, are the k-th convergents, an even `k` below the number and an odd `k` above it. The first four end at `PI_LAST`, `E_LAST`, `LN2_LAST`, `LN10_LAST` (more than thirty true digits between the two last); `golden` and `root` stop the program past what `i64` holds. `whole_root(n)` is the whole part of a square root; `times(x, ratio)` is `x` times one, to the nearest. Keep pi as a factor as long as you can and multiply by a ratio once, at the end. See `examples/pi_and_e.anu`.

`mod measured;` computes with numbers that know their error: a number is `[one, pi, e, bound]`, rationals, for `one + pi*PI + e*E` within `bound`. `exact`, `pi`, `e`, `about` make them, `add sub mul div` take a journal `[bool; 2]` and print a warning at the first loss of precision and again when the error is more than one part in 10^9 of the value. `pi` and `e` stay names, and lose nothing, until two of them are multiplied or divided. See `examples/losses.anu`.

`mod si;` holds the seven defining constants of the SI, exact by definition, `SPEED_OF_LIGHT` among them, the irrational ones that follow from them (`reduced_planck()`, `stefan_boltzmann()`, `first_radiation()`, `wien_wavelength()`, `wien_frequency()`, each as `Bounds { low, ten }` with nineteen true digits), and `gigahertz(picometres)`, `picometres(gigahertz)`, `light_milliseconds(kilometres)` in integers, rounded down. For an exact value write it with plain numbers: `299792458 / 540000000000000` is a rational.

`system::i32_from_i64(x)` converts `i64` to `i32` and stops the program if the value does not fit.

`use system::gcd;` - `gcd(a, b)` is the greatest common divisor of two `i64`, never negative; `gcd(0, 0)` is 0, and `gcd(i64::MIN, 0)` stops the program.

`use system::clock;` - `clock()` is the time of the computer's clock in `i64` nanoseconds of UTC since
1.1.1970, leap seconds not counted: as right as that clock is. `mod time;` gives it as `now()`, a
`Time`. A function run on several cores may not call it.

`use system::times_over;` - `times_over(a, b, c)` is `a * b / c` in `i64` with a product of 128 bits, to the nearest, halves away from zero; it stops the program when `c` is 0 or the result does not fit.

Known limits: `println!` takes at most eight values, and the literal `-2147483648i32` is refused.
