# One function, three executors

The processor, the graphics card and an FPGA run the same Anu function and give the same bits.

| File | What it is |
|---|---|
| `work.anu` | the function; computed by `system::parallel_map` and `system::gpu_map` |
| `verilog.anu` | turns that function into a SystemVerilog module; written in Anu |
| `pipe.anu` | turns a function into a pipeline: a question every clock; loops, arrays, `i64`, memory |
| `source.anu` | what both read a program with |
| [`bits/`](bits/README.md) | an experiment: a program as bits; `pipe.anu` makes the same circuit from them |
| `tb.sv` | runs the module in a simulator |
| `farm.sv`, `tb-farm.sv` | many modules behind one queue: ask with a number, take the answer later |
| `stops.anu` | a function that stops for some inputs: the circuit must say `bad` for exactly those |
| `calls.anu` | calls of other functions, divisions in loops and conditions, returns from the middle |
| `gears.anu` | one job for all three at once: every pair of pairs of gear wheels |
| `fraction.anu`, `fraction-sum.anu` | the product and the sum of two fractions in lowest terms every clock, without a division |
| `chance-one.anu`, `chance-one.sh` | programs full of divisions written by chance: `verilog.anu` must say what Anu says |
| `dark.anu` | a small function for the pipeline |
| `chance.anu`, `tb-chance.sv`, `chance.sh` | programs written by chance: the pipeline must say what Anu says |
| `run.sh` | builds, simulates and compares |

```
ANU=path/to/anu sh examples/together/run.sh /tmp/together
```

## The rule

One source, a small part of the language, **the same bits or a stop**. The part is what the card already
takes: `u32` and `bool`, `+ - * / %`, comparisons, `&& || !`, `let`, `=`, `+=`, `-=`, `if`, `while`,
`return`, `u32` constants. The circuit also takes calls of other functions of the program. Arrays, other
types and memory are for the [pipeline](#a-pipeline).

## Many things in one clock

What a board is good at is doing much at the same time, so the circuit does in one clock everything that
does not wait for something else in it: assignments one after another, a condition, what follows on each
of its sides, and the jump back. In `work.anu` one step of a Collatz walk was four or five clocks and is
now one.

A division takes its time instead: one binary digit of the answer a clock, and only as many as the left
side can have. Divisions that do not wait for one another are done together, up to four at once, also when
they stand in statements one after another; the quotient and the rest of the same two sides are one division.
A division by a power of two is a shift.

The translator follows how large a value can be: `x % 1000 + 1` cannot overflow, so nothing is built to
watch for it.

The processor owns the whole meaning and does the work when the card or the board cannot. The card
takes many equal pieces at once. The board takes a stream that never ends and needs the same time for
every piece.

## A pipeline

`pipe.exe < program.anu` makes a pipeline: it takes a new question **every clock**, and the answers come in
order, each after the same time. Every stage holds a different question.

```
fn work(x: u32) -> u32
fn work(q: &Question, m: &mut Memory) -> Answer
```

- **Values:** `bool`, `u8`, `u32`, `i64`, `usize`, arrays and structures of them.
- **Loops** are written out turn by turn, so whether a loop goes on may not depend on the question.
- **`if`:** both ways are computed and one is taken. **Calls** are written out in their place.
- **Memory:** what is given as `&mut` stays from question to question, all zeros at first. A number is a
  register, an array of numbers is one memory with one place read and written for a question, an array of
  structures is as many separate things side by side.
- A question that needs what an earlier one has not yet written waits for it by itself.
- **Digits:** the least and the most of every value are followed, so a number is only as wide as it must be
  and a check that cannot fail costs nothing. Where a number in the memory could grow without end, an
  `assert!` has to say how far; Anu stops there too.
- **Divisions** find two binary digits a stage; by a power of two they are shifts.

An example is Zdohad's eye, [eye.anu](../zdohad/eye.anu): 14 rows of 63 weights, 98 multiplications and one
division for a point. Its circuit was written by hand before; now `pipe.anu` makes it.

## Measured on 30.12.2026

The function of `work.anu` (eight Collatz walks), 64 inputs:

| Where | Result |
|---|---|
| processor and GTX 1050 Ti | the same lines |
| simulated circuit (Icarus Verilog) | the same lines, about 860 clocks an input (4800 before) |
| `stops.anu`, simulated | stops on the same 40 inputs of 64 |
| `calls.anu`, simulated | the same lines |
| Tang Primer 25K (GW5A-25) at 50 MHz, 32 modules | the same sums and the same 718 stops for a million inputs, 1.49 million a second |

## All three at once

`gears.anu` asks which gear wheels turn a year into months: four wheels of 16 to 271 teeth are exactly as many
questions as there are `u32` numbers. Whoever is free takes the next piece, the longer the faster it is
(`razom.rs` in fpga-lisp, `zdohad/z-anu`). At the end each does again a piece of another; they agreed.
All 4 294 967 296 questions, 31.12.2026, i5-6400, GTX 1050 Ti, Tang Primer 25K at 50 MHz:

| Who | Adding up in one thread of the computer, million a second | Each adds up its own | Each also looks for the best |
|---|---:|---:|---:|
| processor, four cores | 18.8 | 75 | 72 |
| graphics card | 22.1 | **1070** | 610 |
| board, one pipeline, 19 % of its logic | 48.5 | 48.5 | 48.9 |

The function never held the card back, the filling and adding around it did. Now a thread of the card makes 64
questions and gives back one number of them (`gpu_map_read`): their sum, their weighted sum, or the least answer with
its place; so each question is computed three times there. Every thread of the processor takes a share
(`parallel_each`). The body of `work` stands twice in the program, because a function for the card may not call; the
check of one worker by another catches a difference between the two.

The best wheels, and all three name them: **169 × 125 / (61 × 28)** = 12.36826698, less than a millionth from the
number given. The Greek wheels 235 / 19 are 0.00015 away.

Together, with starting the programs: the card and the board 7.4 s, 580 million a second, 8 % of it from the board;
the card alone 7.7 s; all three 10.7 s. So here the processor helps more by staying free to serve the card. Before
looking for the best it was 4.7, 4.8 and 6.0 s; pieces of equal length were worse still, 13.7 s.

Several dividers in `verilog.anu`: eight programs by chance need 1.5 to 2.7 times fewer clocks than with one.
The fourth of them, synthesized alone: 38016 clocks became 15744, for 1622 of logic instead of 1217 and 1035
registers instead of 562. `work.anu` has no such divisions and its circuit has not changed.

## Exact fractions

`fraction.anu` multiplies two fractions, `fraction-sum.anu` adds them, and the answer is in lowest terms. No
division anywhere: the greatest common divisor by halving and subtracting (Stein), then the exact quotient from its
lowest digit up, also by subtracting and halving. What can be shared is taken out before multiplying, so the numbers
stay short. For a sum with `g = gcd(b, d)` only a part of `g` can still be shared, and only that is sought.

Measured on 30.12.2026, Tang Primer 25K at 50 MHz, everything with the frame for measuring:

| | Product | Sum |
|---|---:|---:|
| parts of a question below | 65536 | 32768 |
| stages, an answer every clock | 37 | 85 |
| answers a second, in blocks of 16 million | 43.6 million | 43.7 million |
| logic | 69 % | 94 % |
| registers | 31 % | 42 % |
| multipliers, of 28 | 7 | 9 |
| clock it can bear | 69.8 MHz | 50.6 MHz |
| four cores of an i5-6400, Euclid with `%`, with filling and adding up arrays | 3.5 to 4.4 million | 4.3 to 5.2 million |

Of each, 67 million answers were done in full by both the board and a program with Euclid's algorithm: the same
sums. 3000 of each were compared with the exact fractions of Anu itself.

The parts grow with every operation: a chain of them needs wider numbers or has to stop, as Anu's integers do.
There are no negative fractions yet, and the two circuits do not fit on this board together.

## Many side by side

`farm.sv` gives each question to a free module and returns the answer with the question's number, so
answers come as they are ready and the asker does not wait: a deferred result. `bad` travels with its
answer.

On the board, 32 modules of `work.anu`, a million inputs, everything measured with the same frame around
them (fpga-lisp, `zdohad/z-anu`):

| Translator | Answers a second | Logic | Clock it can bear |
|---|---:|---:|---:|
| one statement a clock | 267 thousand | 72 % | 51 MHz |
| all that is ready in one clock | 1 494 thousand | 63 % | 55 MHz |

One core of an i5-6400 does 349 thousand of them a second.

The darkness of a point of an old plate (`dark.anu` of fpga-lisp), all 65536 inputs and then 16 million,
the same as on the processor:

| Form | Answers a second | Logic | Multipliers |
|---|---:|---:|---:|
| 24 modules side by side | 49.3 million | 48 % | 28 |
| one pipeline | 50 million, one a clock | 9 % | 3 |

A core of the processor does about 370 million of these small ones a second. The board's advantage is an
answer after a fixed time while the computer stays free.

Zdohad's eye with the memory of the sky around it, 100 pictures five times over, the same numbers as Anu
(fpga-lisp, `zdohad/oko-anu`):

| Circuit | Logic | Block memory | Multipliers | Clock it can bear | A pass |
|---|---:|---:|---:|---:|---:|
| written by hand | 33 % | 53 of 56 | 28 | 71 MHz | 0.53 s |
| made of `eye.anu` | 43 % | 37 of 56 | 28 | 58 MHz | 0.53 s |

## Multiplication by a constant

It is made of shifts with additions and subtractions, `135 x = 128 x + 8 x - x`, and its overflow is one
comparison; a product of two variables takes a multiplier. The subtraction matters: the Gowin synthesizer
V1.9.12.04 made wrong circuits of plain sums of shifts (`x + 2 x + 4 x + 128 x` gave 139 for `x = 1`), for
64 constants of 96 tried, and of none of the differences. A small example is in fpga-lisp,
`zdohad/z-anu/khyba-gowin`.

The same synthesizer draws a sum of products into the multipliers and loses a clock on the way: four products
with registers around them gave only wrong answers. `pipe.anu` marks each product with `syn_keep`, and then
they are right. So check the circuit that the synthesizer made, not only the one given to it; `skhema.sh` there
does so.

## Not yet

- A pipeline whose loops turn as long as the question says: that is `verilog.anu`, one question at a time.
- More than one place of one array of the memory for a question; choosing among an array of structures by the
  question.
- In `verilog.anu` other work waits until the divisions are done.
- `gpu_map` of a function that calls others: the body of `work` would then stand once in `gears.anu`.
- In `verilog.anu`, a call to the right of `&&` or `||`.
- `anu` choosing the executor itself, and starting work on the card to collect the result later.
- The translation inside the compiler.
