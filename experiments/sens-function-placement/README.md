# SENS function-placement experiment

[Ukrainian version](README.uk.md)

This experiment ports the SENS function-placement algorithm to the Anu core language. The original SENS implementation reads its own `lib/*.lisp` data; the Anu program reads the numeric inputs and does not ratify any SENS data.

The Python verifier has been removed. The recorded result is historical and is
not reproduced by the current Rust test suite.

**Historical result:** all 3,961 placement codes matched the reference when run
with `rustc`. The placement step took 0.5–0.8 s, compared with 3.2–3.6 s for
the former Python implementation on the measured machine, excluding input
loading. The reference compares weighted relationships using floating-point
values; the Anu version compares them exactly as integers, and both agreed on
this data.

The experiment records practical language limits found during the port, including a 65,536-byte input ceiling and the lack of a built-in sort operation. The task fit without expanding the language.
