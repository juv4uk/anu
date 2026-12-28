# Pinned AVX2 Fill Crossover Runs on i5-6400

This report supplements the initial native Windows run. Three repeat runs used
the AVX2 fill benchmark with process affinity pinned to logical CPU 0.

## Host and method

- Host: Intel Core i5-6400, Windows 11 Pro, 4 cores / 4 logical CPUs.
- Windows reported `HypervisorPresent=False`; the benchmark binary reported AVX2.
- The benchmark pinned itself to logical CPU 0. This prevents migration between
  CPUs, but does not reserve the CPU from other Windows work or eliminate background noise.
- Each run tested 23 array lengths from 8 through 16,384 elements, with 5 warmups
  and 25 measured process executions per path and length.
- Each measured process performs at least 2,000,000 element writes (or 512 fills)
  and validates its output. Timing includes process startup and output handling;
  it is not an isolated instruction-throughput measurement.
- The CSV ratio is `scalar median / AVX2 median`; a ratio above 1 means the AVX2
  executable had the lower median for that size.

## Results

AVX2 had the lower median for 15 of 23 lengths in run 1, 14 of 23 in run 2, and
17 of 23 in run 3. The winner changed for 11 of 23 lengths between runs 1 and 2,
11 of 23 between runs 2 and 3, and 6 of 23 between runs 1 and 3. Across all three
runs, only 7 lengths consistently favored AVX2 and 2 consistently favored scalar;
the other 14 changed winner. These results do not support a stable performance
crossover threshold.

| Elements | Run 1 scalar / AVX2 median (ns/fill) | Ratio 1 | Run 2 scalar / AVX2 median (ns/fill) | Ratio 2 | Run 3 scalar / AVX2 median (ns/fill) | Ratio 3 |
|---:|---:|---:|---:|---:|---:|---:|
| 8 | 42.158 / 35.477 | 1.18834 | 40.567 / 33.639 | 1.20595 | 36.421 / 29.598 | 1.23055 |
| 16 | 64.352 / 55.029 | 1.16942 | 62.489 / 70.625 | 0.88480 | 54.875 / 50.175 | 1.09367 |
| 32 | 105.909 / 109.933 | 0.96340 | 98.976 / 93.594 | 1.05751 | 101.130 / 97.258 | 1.03981 |
| 4,096 | 11,229.688 / 11,637.891 | 0.96492 | 10,488.672 / 10,699.023 | 0.98034 | 11,166.602 / 11,565.234 | 0.96553 |
| 16,384 | 13,525.586 / 13,151.758 | 1.02842 | 12,199.609 / 11,811.914 | 1.03282 | 12,783.398 / 11,774.414 | 1.08569 |

Raw data:

- [Pinned run 1](../../benches/results/avx2-fill-crossover-windows-i5-6400-pinned-2026-12-28.csv)
- [Pinned repeat](../../benches/results/avx2-fill-crossover-windows-i5-6400-pinned-repeat-2026-12-28.csv)
- [Pinned repeat 2](../../benches/results/avx2-fill-crossover-windows-i5-6400-pinned-repeat-2-2026-12-28.csv)
- [Original unpinned run and report](AVX2-FILL-CROSSOVER-WINDOWS-2026-12-28.md)

## Decision and limits

The compiler threshold remains 8 elements because that is the width of one YMM
vector, not because this benchmark established a performance crossover. The
results are host-specific and include process overhead. They do not prove a
portable speedup, apply to GPU execution, or replace the separate CML evidence
tracked in [issue #69](https://github.com/juv4uk/anu/issues/69). The Anu
generation-6 work is tracked in [issue #780](https://github.com/juv4uk/anu/issues/780).
