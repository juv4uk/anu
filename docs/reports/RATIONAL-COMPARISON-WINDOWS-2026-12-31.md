# Rational comparison optimization — Windows — 2026-12-31

[Українська версія](RATIONAL-COMPARISON-WINDOWS-2026-12-31.uk.md)

## Summary

The positive rational comparator now returns directly when denominators are equal. When denominator limb counts differ by more than one, it also checks whether the larger denominator is an exact multiple of the smaller and compares the corresponding scaled numerators. Other cases retain the continued-fraction comparison. `big_compare` now handles inline limbs directly and reads heap limbs without routing through `big_limb`.

All 27 benchmark results matched `num-rational` 0.4.2 `BigRational` exactly. For the primary same-denominator / exact-denominator-ratio workloads, the median Anu invocation time improved by 9.16×–14.10×. Three adjacent-Fibonacci controls that use the general continued-fraction path were not slower in this run.

## Method

- Host: Windows x86-64, Intel Core i5-6400 @ 2.70 GHz; hypervisor present.
- The before and after runs each used 1 warmup and 9 samples. The release CLI was rebuilt with each corresponding `lib/fraction.ану` before its benchmark run; that CLI then built each generated benchmark program.
- The harness measures each Anu process with Rust `Instant`; reported times include process startup and output handling. The program's own clock value is checked for valid output but is not used as the elapsed-time source.
- Each timed run repeats the comparison 2,000 times for small values, 100 times for medium values, and 10 times for large values. The adjacent-Fibonacci controls use the same repetition counts.
- Each result was compared exactly against `BigRational`; timings below are full-invocation medians, not per-operation times. Rust-vs-Anu ratios are intentionally omitted because the Anu timing includes process startup while the Rust reference executes in-process.

## Results

### Primary comparison workloads

| Workload | Comparisons per run | Before (ms) | After (ms) | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Small, equal denominators | 2,000 | 99.543 | 7.059 | 14.10× |
| Medium, exact denominator ratio | 100 | 187.800 | 19.407 | 9.68× |
| Large, equal denominators | 10 | 602.783 | 65.800 | 9.16× |

### Adjacent-Fibonacci controls

These pairs have different denominators and exercise the continued-fraction fallback.

| Workload | Comparisons per run | Before (ms) | After (ms) | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Small | 2,000 | 150.245 | 128.873 | 1.17× |
| Medium | 100 | 357.923 | 354.404 | 1.01× |
| Large | 10 | 730.189 | 689.029 | 1.06× |

The full CSV files are [`before`](../../benches/results/rational-compare-before-2026-12-31.csv) and [`after`](../../benches/results/rational-compare-after-2026-12-31.csv).

## References

- [Rust `Instant`](https://doc.rust-lang.org/std/time/struct.Instant.html)
- [`num-rational` 0.4.2 `BigRational`](https://docs.rs/num-rational/0.4.2/num_rational/type.BigRational.html)