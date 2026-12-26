# SENS D3 placement experiment

[Ukrainian version](README.uk.md)

This experiment implements the SENS D3 placement task in the Anu core language. The program enumerates all placements of eight D3 functions using the rules represented in the SENS project. It reads the ratified input record at run time and does not ratify or modify SENS tables.

The Python verifier has been removed. The recorded result is historical and is
not reproduced by the current Rust test suite.

**Historical result:** all 28 output rows matched the reference on the first
run, both with `rustc` and Rattle. On the measured machine, the reported times
were 0.54 s for `rustc`, 0.08 s for Rattle, and 0.35 s for the Python
enumeration. The algorithms differ, so the timings are only indicative.

The experiment also records language limitations encountered during the port: the absence of `for` and bitwise operations at that time. The missing shared-module capability was addressed in the same development period.
