# One function, three executors

The processor, the graphics card and an FPGA run the same Anu function and give the same bits.

| File | What it is |
|---|---|
| `work.anu` | the function; computed by `system::parallel_map` and `system::gpu_map` |
| `verilog.anu` | turns that function into a SystemVerilog module; written in Anu |
| `tb.sv` | runs the module in a simulator |
| `farm.sv`, `tb-farm.sv` | many modules behind one queue: ask with a number, take the answer later |
| `stops.anu` | a function that stops for some inputs: the circuit must say `bad` for exactly those |
| `run.sh` | builds, simulates and compares |

```
ANU=path/to/anu sh examples/together/run.sh /tmp/together
```

## The rule

One source, a small part of the language, **the same bits or a stop**. The part is what the card already
takes: `u32` and `bool`, `+ - * / %`, comparisons, `&& || !`, `let`, `=`, `+=`, `-=`, `if`, `while`,
`return`, `u32` constants. No calls, arrays or other types.

The processor owns the whole meaning and does the work when the card or the board cannot. The card
takes many equal pieces at once. The board takes a stream that never ends and needs the same time for
every piece; Zdohad's eye in [fpga-lisp](https://github.com/juv4uk/fpga-lisp/tree/main/zdohad) is such
a circuit, written by hand.

## Measured on 30.12.2026

The function of `work.anu` (eight Collatz walks), 64 inputs:

| Where | Result |
|---|---|
| processor and GTX 1050 Ti | the same lines |
| simulated circuit (Icarus Verilog) | the same lines, about 4800 clocks an input |
| `stops.anu`, simulated | stops on the same 40 inputs of 64 |
| Gowin, Tang Primer 25K (GW5A-25), synthesis and placing only | fits; see below |

At 50 MHz one module does about 10 thousand inputs a second.

## Many side by side

`farm.sv` gives each question to a free module and returns the answer with the question's number, so
answers come as they are ready and the asker does not wait: a deferred result. `bad` travels with its
answer.

| Modules | Clocks for the 64 inputs, simulated | Gowin |
|---|---|---|
| 1 | 309931 | |
| 14 | 25783, twelve times faster | |
| 32 | | 14973 LUT (65%), no multiplier, 51 MHz |
| 40 | 12298, twenty-five times faster | 18841 LUT (82%), no multiplier, 52 MHz |

Forty at 50 MHz do about 260 thousand of these inputs a second (64 are too few to keep all of them busy
to the end). A multiplication by a constant with few one bits is made of shifts and additions, and its
overflow is one comparison, so this function uses none of the 28 multipliers; a product of two
variables still takes them. Now the logic runs out first. The processor and the card are still faster at
this; a board wins where the answer must come in a fixed time, or the computer must stay free. Nothing
has been loaded onto the board.

## Not yet

- Loading the module and passing data to it: fpga-lisp has a measured cable.
- `anu` choosing the executor itself, and starting work on the card to collect the result later.
- Arrays in block memory; smaller modules.
- The translation inside the compiler: today `verilog.anu` reads only `fn work(x: u32) -> u32`.
