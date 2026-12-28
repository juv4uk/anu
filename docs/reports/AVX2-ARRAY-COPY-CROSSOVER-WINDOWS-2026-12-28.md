# AVX2 fixed-size array-copy measurement on Windows

[Ukrainian version](AVX2-ARRAY-COPY-CROSSOVER-WINDOWS-2026-12-28.uk.md)

## Result

The generated AVX2 `i32` array-copy path had a lower median normalized time at
3 of 23 tested lengths: 12, 3,072, and 4,096 elements. Results do not show a
consistent transition: AVX2 was slower at adjacent sizes, and the 12-element
run had a large range. This run does not establish a reliable crossover size.
The compiler's existing eight-element guard remains based on one YMM vector
holding eight `i32` elements; it is not a measured speed threshold.

## Machine and method

- Machine: Intel Core i5-6400, 4 cores / 4 logical processors, Windows build
  `26300`; Windows reported `HypervisorPresent=False`.
- The benchmark process was pinned to logical CPU 0. Affinity prevents process
  migration, but it does not reserve the CPU or eliminate background work.
- Tested fixed array lengths: 8 through 16,384 elements, across 23 sizes.
- Each timed executable made at least 2,000,000 array-element copies, or at
  least 512 whole-array copies for the larger sizes. Each length used 3 warmups
  and 15 measured executions per path.
- The `i32` candidate and `u32` control were compiled from otherwise equivalent
  Anu programs. The harness checked for the expected guarded AVX2 copy
  instructions, the scalar `REP MOVSB` path, successful exit, empty stderr, and
  identical exact output before accepting timings.
- Reported nanoseconds per copy are process wall time divided by the number of
  copies. Process startup and output handling remain included, so these numbers
  are not isolated instruction latency or memory-bandwidth measurements.

## Selected medians

| Elements | Copies per process | Scalar `u32` (ns/copy) | AVX2 `i32` plus dispatch (ns/copy) | Lower median |
|---:|---:|---:|---:|---|
| 8 | 250,000 | 86.656 | 111.541 | Scalar |
| 12 | 166,667 | 110.385 | 81.505 | AVX2 |
| 64 | 31,250 | 226.083 | 248.157 | Scalar |
| 384 | 5,209 | 1,180.035 | 1,294.567 | Scalar |
| 3,072 | 652 | 10,488.497 | 10,406.748 | AVX2 (0.8%) |
| 4,096 | 512 | 13,914.648 | 13,480.664 | AVX2 (3.2%) |
| 16,384 | 512 | 19,539.453 | 21,400.000 | Scalar |

The complete 23-size dataset, including min/median/max for all 15 samples, is in
[`benches/results/avx2-array-copy-crossover-windows-i5-6400-2026-12-28.csv`](../../benches/results/avx2-array-copy-crossover-windows-i5-6400-2026-12-28.csv).
Some ranges contain large outliers, consistent with host scheduling noise. Do
not use this single run to select a threshold or claim a portable speedup.

This benchmark measures the Anu PE compiler path on the named Windows host. It
does not measure the Linux self-hosted compiler, CML's separate crossover
constant, GPU execution, or a core reserved from operating-system activity.