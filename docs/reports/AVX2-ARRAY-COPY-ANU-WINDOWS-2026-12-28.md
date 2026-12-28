# Anu AVX2 array-copy benchmark on Windows

[Ukrainian version](AVX2-ARRAY-COPY-ANU-WINDOWS-2026-12-28.uk.md)

## Result

The Anu benchmark ran on the Windows 11 x86-64 development host with an Intel
Core i5-6400. It pinned the process to logical CPU 0, detected AVX2, and read a
10 MHz Windows performance-counter frequency. Each size used two warmups and
five timed samples using the release Anu CLI. The second run also checked the
Windows workflow's CSV capture and parser. Raw results are saved in the primary
[`benchmark CSV`](../../benches/results/avx2-array-copy-anu-windows-i5-6400-2026-12-28.csv)
and the [workflow-check CSV](../../benches/results/avx2-array-copy-anu-windows-i5-6400-workflow-check-2026-12-28.csv).
The benchmark code is
[`benches/avx2_array_copy_crossover.anu`](../../benches/avx2_array_copy_crossover.anu);

| Elements | Copies/sample | Run 1 scalar / AVX2 median (ns/copy) | Run 2 scalar / AVX2 median (ns/copy) |
| ---: | ---: | ---: | ---: |
| 8 | 250,000 | 34 / 60 | 50 / 90 |
| 512 | 3,906 | 82 / 119 | 88 / 128 |
| 16,384 | 512 | 3,610 / 3,749 | 4,070 / 4,292 |

AVX2 had a slower median in both runs at all three tested sizes. The wide sample
ranges (for example, 12,430 ns/copy maximum for the second 16,384-element AVX2
run) show substantial noise. These two short runs do not establish a stable
crossover or justify changing the eight-element vector-width guard.

## Method and limits

The benchmark runs entirely as an Anu program. It uses `system::pin_cpu()` to
set process affinity, `system::ticks()` and `system::tick_hz()` for a monotonic
timer, and `system::avx2()` to verify the runtime feature gate. The scalar
control copies `u32` arrays; the candidate copies equal-sized `i32` arrays using
the guarded YMM load/store path and scalar fallback. Both paths check the exact
sum after each timed loop. Array initialization and warmups occur outside the
timed intervals; process startup and output handling are also excluded.

Anu currently has no generic or dynamic-size array type, so this first port uses
three statically specialized representative sizes instead of all 23 lengths in
the former Rust harness. Only these sizes and five samples per run were measured.
CPU affinity prevents
migration but does not reserve a physical core from other Windows work. Treat
these values as diagnostic results for this host and these runs, not as a
portable performance claim. The older 23-size report measures a separate Rust
harness with a process launch per sample and remains historical evidence; its
timings are not directly comparable to this in-process Anu benchmark.