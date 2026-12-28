# AVX2 Fill Crossover: WSL i5-6400 (2026-12-28)

This is an exploratory result from WSL2, not the pinned physical-host result
required by [issue #69](https://github.com/juv4uk/anu/issues/69). Do not use it to
select or justify the crossover threshold for bare-metal Skylake.

## Environment and method

- Reported CPU: Intel Core i5-6400 @ 2.70 GHz; AVX2 exposed.
- Execution environment: Kali WSL2, Linux kernel `6.18.58.1-microsoft-standard-WSL2`; the `hypervisor` CPU flag was present. WSL exposed three virtual CPUs; the measured process was pinned to allowed CPU 0.
- Tool versions: `cargo 1.99.0-nightly (eb98b54bc 2026-08-11)` and `rustc 1.99.0-nightly (d453bdd8f 2026-08-14)`.
- Generation-6 Anu compiler source: commit `9a5b43cd`.
- Command: `taskset -c 0 cargo bench --locked --bench avx2_fill_crossover -- --samples 25 --warmups 5 --output target/avx2-fill-crossover.csv`.
- The harness compared scalar `u32` `REP STOSD` fills with `i32` AVX2 fills, including runtime feature checks. It tested 23 lengths from 8 through 16,384 elements, alternated execution order, and checked the emitted instructions and program output.
- Each sample ran at least two million element writes or 512 fills. Times include process startup and output capture and are normalized per fill.

The full per-size min/median/max data is in
[`benches/results/avx2-fill-crossover-wsl-i5-6400-2026-12-28.csv`](../../benches/results/avx2-fill-crossover-wsl-i5-6400-2026-12-28.csv).

## Result

No crossover was observed. AVX2 plus dispatch was slower at all 23 tested sizes.
At 8 elements, median time was 14.279 ns for scalar and 1,522.010 ns for AVX2
plus dispatch. At 16,384 elements, it was 2,252.539 ns scalar and 3,520.312 ns
AVX2 plus dispatch; the latter was about 1.56 times slower.

This result is specific to the virtualized WSL environment and includes
per-fill CPU/OS feature dispatch. It does not show whether the AVX2 path crosses
over on bare-metal i5-6400 hardware. Keep issue #69 open and repeat the pinned
physical-host measurement before changing or claiming a performance threshold.