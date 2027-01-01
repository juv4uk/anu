# Examples

[Ukrainian version](README.uk.md)

This directory contains standalone Anu program examples and small standalone Rattle examples. Anu programs are compiler inputs, but they are not Cargo package targets.

- `rattle/hello.rt` — a basic Rust-dialect example.
- `rattle/checked-hello.rt` — an example using the experimental Checked dialect.
- `rattle/trap.rt` — an out-of-bounds access case used to demonstrate runtime checking.

Run the examples with the scripts in `../scripts/`.

## Anu programs

- `zdohad/` — the guesser that looks at the sky and says what does not fit: [its map](zdohad/README.md) and [what is not done](zdohad/TASKS.md).
- `leap_second.anu` — exact time with `mod time;`: the leap second of 2016 and the moment J2000.
- `physics/orbit.anu` — a sun and two planets with `mod gravity;`: 100000 steps forward and back to the very start. Run it with `anu run`.
- `physics/earth.anu` — the Sun, the Earth and the Moon with their real GM: how long a month and a year take.
- `physics/century.anu` — the Sun, the planets and the Moon for a hundred years, within 1.14 minutes of arc of JPL Horizons for the Moon.
- `physics/sky_now.anu` — where the Sun, the Moon and the planets are at a given UTC moment (`sky_now 2026-12-30 12:00`, or now without arguments; with `50.45 30.52` also where to look from that place); the Moon within 1.5 minutes of arc of JPL Horizons.
- `together/` — one function on the processor, the graphics card and an FPGA, with the same bits.
- `siddhanta/check.anu`, `epoch.anu` — the periods of the Surya Siddhanta and of Aryabhata against modern measurements in exact fractions, and where the planets really stood when the Kali yuga began.
- `siddhanta/parade.anu` — when the mean Sun and five planets stood closest between 3000 BC and AD 3000.
- `siddhanta/ratios.anu` — the distances of the planets from the Sun that the epicycles of the Surya Siddhanta hold, its sine table, the sizes of the Moon and the Sun, and pi.
- `gcd.anu` — Euclid's algorithm for the greatest common divisor of 48 and 18.
- `harmonic.anu` — sums the first ten terms of the harmonic series using exact rationals.
- `sort_array.anu` — sorts a fixed-size integer array with bubble sort.
- `service_injection.anu` — passes a function as a replaceable service, keeping behavior testable without a built-in effect system.
- `seeded_property_check.anu` — checks page-count invariants on repeatable pseudo-random inputs from a printed seed; it does not shrink failures.
- `counterexample_shrinking.anu` — repeatedly halves a failing page-count input while the same bug remains; this small heuristic does not guarantee a globally minimal counterexample.
- `reachability_guard.anu` — tracks whether empty, exact-page, and partial-page cases were actually checked, guarding against vacuous passes.
- `finite_state_model_check.anu` — explores every reachable state of a small two-process model with breadth-first search and checks mutual exclusion; this covers only the stated finite model.
- `sum.anu` — sums the integers from 1 through 10.
