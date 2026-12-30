# One function, three executors

The processor, the graphics card and an FPGA run the same Anu function and give the same bits.

| File | What it is |
|---|---|
| `work.anu` | the function; computed by `system::parallel_map` and `system::gpu_map` |
| `verilog.anu` | turns that function into a SystemVerilog module; written in Anu |
| `tb.sv` | runs the module in a simulator |
| `farm.sv`, `tb-farm.sv` | many modules behind one queue: ask with a number, take the answer later |
| `stops.anu` | a function that stops for some inputs: the circuit must say `bad` for exactly those |
| `calls.anu` | calls of other functions, divisions in loops and conditions, returns from the middle |
| `dark.anu` | a function without loops, for the pipeline |
| `run.sh` | builds, simulates and compares |

```
ANU=path/to/anu sh examples/together/run.sh /tmp/together
```

## The rule

One source, a small part of the language, **the same bits or a stop**. The part is what the card already
takes: `u32` and `bool`, `+ - * / %`, comparisons, `&& || !`, `let`, `=`, `+=`, `-=`, `if`, `while`,
`return`, `u32` constants. The circuit also takes calls of other functions of the program. No arrays or
other types.

## Many things in one clock

What a board is good at is doing much at the same time, so the circuit does in one clock everything that
does not wait for something else in it: assignments one after another, a condition, what follows on each
of its sides, and the jump back. In `work.anu` one step of a Collatz walk was four or five clocks and is
now one.

A division takes its time instead: one binary digit of the answer a clock, and only as many as the left
side can have. A module has one divider. A division by a power of two is a shift.

The translator follows how large a value can be: `x % 1000 + 1` cannot overflow, so nothing is built to
watch for it.

The processor owns the whole meaning and does the work when the card or the board cannot. The card
takes many equal pieces at once. The board takes a stream that never ends and needs the same time for
every piece; Zdohad's eye in [fpga-lisp](https://github.com/juv4uk/fpga-lisp/tree/main/zdohad) is such
a circuit, written by hand.

## A pipeline

`verilog.exe pipe < program.anu` makes a pipeline instead, a module of the form of `farm.sv`: it takes a
new input **every clock**, and the answers come in order, each after the same time. The function must have
no loops. Every stage holds a different question; a register goes on only as far as somebody still reads
it, and only as wide as its values can be. A division finds two binary digits a stage.

## Measured on 30.12.2026

The function of `work.anu` (eight Collatz walks), 64 inputs:

| Where | Result |
|---|---|
| processor and GTX 1050 Ti | the same lines |
| simulated circuit (Icarus Verilog) | the same lines, about 860 clocks an input (4800 before) |
| `stops.anu`, simulated | stops on the same 40 inputs of 64 |
| `calls.anu`, simulated | the same lines |
| Tang Primer 25K (GW5A-25) at 50 MHz, 32 modules | the same sums and the same 718 stops for a million inputs, 1.49 million a second |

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

## Multiplication by a constant

It is made of shifts with additions and subtractions, `135 x = 128 x + 8 x - x`, and its overflow is one
comparison; a product of two variables takes a multiplier. The subtraction matters: the Gowin synthesizer
V1.9.12.04 made wrong circuits of plain sums of shifts (`x + 2 x + 4 x + 128 x` gave 139 for `x = 1`), for
64 constants of 96 tried, and of none of the differences. A small example is in fpga-lisp,
`zdohad/z-anu/khyba-gowin`. A sum of shifts that the program itself writes can still meet this, so check
the circuit that the synthesizer made, not only the one given to it; `skhema.sh` there does so.
## Not yet

- Loops with a known number of turns in a pipeline.
- One division at a time in a module that is not a pipeline; other work waits for it.
- A call to the right of `&&` or `||`.
- `anu` choosing the executor itself, and starting work on the card to collect the result later.
- Arrays in block memory; smaller modules.
- The translation inside the compiler: today `verilog.anu` reads only `fn work(x: u32) -> u32`.
