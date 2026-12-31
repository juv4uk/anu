# Exact rational arithmetic benchmark — Windows, 2026-12-31

[Ukrainian version](RATIONAL-ARITHMETIC-BENCHMARK-WINDOWS-2026-12-31.uk.md)

## Summary

All 24 workloads produced identical exact results in Anu and Rust. On this
Windows run, Anu's direct arithmetic cases took about 145–198 times longer for
the small operands, 175–2,086 times longer for the medium operands, and about
12,000–15,600 times longer for large additions, multiplications, and divisions.
The near-equal large comparison is timer-limited on the Rust side, so its raw
ratio is not meaningful. These are measurements of Anu's rational runtime
against Rust's `num-rational::BigRational`, not a comparison of compilers alone.

## Environment and method

- Anu source revision: `275b5561527d25aa03b46cceb80d6f9a6658259f`.
- Windows x86-64; Intel Core i5-6400 at 2.70 GHz. Windows reports
  `HypervisorPresent=True`; do not interpret this as a bare-metal result.
- `rustc 1.99.0-nightly (d453bdd8f 2026-08-14)` and
  `cargo 1.99.0-nightly (eb98b54bc 2026-08-11)`.
- Rust reference: `num-rational 0.4.2`, `num-bigint 0.4.8`,
  `num-traits 0.2.19` (separate lockfile under `benches/rational/`; root
  dependencies were not changed).
- The 12 direct cases cover `+`, `*`, `/`, and `<` at three input scales:
  6/4, 40/38, and 120/118 decimal digits for numerator/denominator
  (approximately 20/14, 133/127, and 399/392 bits). Comparison inputs are
  neighboring Fibonacci convergents with a shared denominator to exercise a
  long continued-fraction comparison.
- Three controls cover addition with shared versus coprime 100-digit
  denominators and multiplication with large cross-canceling factors. Nine
  algorithm workloads cover harmonic sums, Wallis products, and repeated
  continued-fraction evaluation at 12, 48, and 128 terms.
- Each reported time is the median of five samples after one warmup. The timed
  sections exclude process startup, input construction, and fraction printing;
  result formatting is replaced by a short logical-width signature. Exact
  printed results were checked before the timed runs. The CSV keeps each raw
  sample and the min/max range.
- Anu times its loop using `system::clock()`, which reports UTC wall-clock
  nanoseconds and is not guaranteed monotonic. Rust uses monotonic
  `std::time::Instant`. Clock correction can affect Anu samples; the 100–700 ns
  Rust results for the single large comparison are near the timer-overhead
  floor and must not be used as a precise speed ratio.

Raw data: [CSV](../../benches/results/rational-arithmetic-windows-2026-12-31.csv).
The harness is in [`benches/rational/`](../../benches/rational/).

## Direct-operation results

Times are nanoseconds per operation; ratios are Anu median divided by Rust
median. Values above 1 mean Anu took longer. Large comparison is shown for
completeness, but its Rust timing is timer-limited.

| Operation | Scale | Anu ns/op | Rust ns/op | Ratio |
|---|---:|---:|---:|---:|
| Add | Small | 199,095 | 1,376 | 145x |
| Multiply | Small | 300,993 | 1,998 | 151x |
| Divide | Small | 400,146 | 2,024 | 198x |
| Compare `<` | Small | 235,217 | 15 | 15,786x |
| Add | Medium | 25,745,170 | 13,200 | 1,950x |
| Multiply | Medium | 29,389,180 | 15,730 | 1,868x |
| Divide | Medium | 33,662,740 | 16,140 | 2,086x |
| Compare `<` | Medium | 9,307,780 | 53,050 | 175x |
| Add | Large | 580,614,400 | 48,200 | 12,046x |
| Multiply | Large | 723,518,000 | 56,600 | 12,783x |
| Divide | Large | 892,578,600 | 57,300 | 15,577x |
| Compare `<` | Large | 423,226,300 | 500* | 846,453x* |

`*` Raw Rust samples range from 100 to 700 ns; the ratio is not a robust
measurement. The Anu median for that comparison is about 423 ms.

## Algorithm workloads

Each row is one complete workload; times are milliseconds.

| Workload | Anu ms | Rust ms | Ratio |
|---|---:|---:|---:|
| Harmonic sum, 12 terms | 1.447 | 0.024 | 62x |
| Wallis product, 12 terms | 6.909 | 0.064 | 108x |
| Continued fraction, 12 terms | 1.945 | 0.024 | 80x |
| Harmonic sum, 48 terms | 21.600 | 0.133 | 162x |
| Wallis product, 48 terms | 293.515 | 0.516 | 569x |
| Continued fraction, 48 terms | 58.628 | 0.181 | 324x |
| Harmonic sum, 128 terms | 372.014 | 0.756 | 492x |
| Wallis product, 128 terms | 10,440.777 | 2.950 | 3,539x |
| Continued fraction, 128 terms | 1,966.216 | 1.268 | 1,550x |

The 128-term Wallis case is the largest measured end-to-end gap: about 10.4 s
in Anu versus 3.0 ms in the Rust reference on this host.

## Where the time appears to go

This is source-based diagnosis plus workload controls, not a profiler breakdown
of time percentages:

- `big_division` in `lib/fraction.anu` scans dividend bits and repeatedly
  shifts, compares, and subtracts limb arrays. `big_gcd` repeatedly calls this
  division routine, so GCD and exact division become expensive as magnitudes
  grow.
- `fraction_add` performs two GCDs and four exact divisions across denominator
  alignment and final reduction. `fraction_mul` performs three GCDs and six
  exact divisions, including its final reduction. `fraction_div` constructs a
  normalized reciprocal before multiplication, adding another reduction.
- The GCD controls are consistent with that cost: 50 additions with a shared
  denominator took 170 ms in Anu; the coprime-denominator control took 444 ms.
  The multiplication control with 100-digit shared cross factors took 169 ms
  for 50 operations. These controls are diagnostic, not a precise attribution
  of time to GCD alone.
- `Fraction` and `Big` are `Copy`, but `Big` stores a pointer, lengths,
  capacity, and four inline limbs. Arithmetic creates result limbs; it does not
  deep-copy all operand limbs. `big_clone` is used by decimal formatting, which
  the timed output avoids. No independent struct-copy microprofile was run, so
  copy cost is not quantified and is not the leading source-level suspect.

## Proposals for a follow-up

No language, library, seed, or compiler changes were made as part of this
benchmark. Suggested experiments, in order:

1. Replace the per-bit long division with a limb-wise quotient/remainder
   algorithm for base-4096 limbs; remeasure GCD, division, comparison, and the
   three algorithm workloads.
2. Add a reduced-result constructor for operations whose cross-cancellation
   proves the result is already reduced. In particular, test multiplication
   without the final GCD and implement division with direct cross-cancellation
   rather than normalizing an intermediate reciprocal.
3. Use the shared-denominator GCD in addition to reduce only the residual
   numerator against the common factor instead of taking a second GCD against
   the full product denominator.
4. If profiling is available later, count `big_division` calls, GCD iterations,
   allocated limb counts, and bytes copied. Do not change struct-copy behavior
   based only on these timings.

One harness observation is separate from the speed results: a minimal program
that divides an unsuffixed rational by a `usize` variable was rejected as `not
yet supported`; the equivalent loop with a rational counter ran successfully.
The benchmark avoids that mixed-type form and does not change or adjudicate the
language reference claim about mixed integer/rational arithmetic.

## Sources

- Anu implementation: [`lib/fraction.anu`](../../lib/fraction.anu),
  [`language/intrinsics.anu`](../../language/intrinsics.anu), and the
  [language reference](../reference/language.md).
- Rust's [monotonic `Instant`](https://doc.rust-lang.org/std/time/struct.Instant.html)
  and benchmarking [`black_box`](https://doc.rust-lang.org/std/hint/fn.black_box.html).
- [`num-rational::BigRational`](https://docs.rs/num-rational/latest/num_rational/type.BigRational.html).
- The Rust Users Forum's [floating-rational discussion](https://users.rust-lang.org/t/floating-rationals-proposal/33160?page=2)
  is background on denominator growth, not a source for the measurements above.