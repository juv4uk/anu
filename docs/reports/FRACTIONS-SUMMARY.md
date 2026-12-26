# Fractions Implementation Summary for Anu

[Ukrainian version](FRACTIONS-SUMMARY.uk.md)
## Overview
Implemented an Anu library for reduced fractions stored as an `i64` numerator and denominator. It is inspired by exact-rational ideas in SENS D12+, but does not implement the SENS numeric-domain ladder or its domain-preserving widening.

## Files Created
- `lib/fraction.anu` - Fraction library module with full fraction API
- `tests/core/15-fraction.anu` - Example/test demonstrating all operations
- `tests/semantics/4-fraction-zero-denominator.anu` - Zero denominator test
- `tests/semantics/4-fraction-division-by-zero.anu` - Division by zero test

## Files Modified
- `../reference/language.uk.md` - Ukrainian documentation (fractions section added)
- `../reference/language.md` - English documentation (fractions section added)
- `docs/CORE.md` - Contents table updated with fractions example
- `tools/core_check.py` - Error messages updated to reference `mod fraction`
- `tests/core/09-checker.anu` - Self-hosted checker messages updated
- `run_tests.py` - Habit messages updated, example count 14

## Key Behavior
- `mod fraction;` imports the fraction library
- `fraction_new(n, d)` builds reduced fraction; den==0 stops program
- Denominator always positive; sign carried by numerator
- `fraction_new(2, 4)` → `1/2` (reduced at construction)
- `fraction_new(3, -6)` → `-1/2` (canonical form)
- `fraction_is_int(r)` → true when den==1
- Fraction operations: `fraction_add`, `fraction_sub`, `fraction_mul`, `fraction_div`; values and intermediate calculations are limited by `i64`, so overflow stops execution even when the mathematically reduced result might fit
- Division by zero stops the program
- Comparisons: `fraction_eq`, `fraction_lt`, `fraction_le`, `fraction_gt`, `fraction_ge`
- `fraction_print(r)` outputs `n` (int) or `n/d` (fraction)
- `println!` works via `fraction_print`

## Tests
- `python run_tests.py` → exit 0, 0 failures
- `python anu.py check tests/core/15-fraction.anu` → ok with correct output
- `python anu.py tests/core/15-fraction.anu` → runs and prints correct values

## Design
- Library module pattern (like `mod bits_uN;`, `mod packed_u12x8;`)
- No float literals; `1.5` still refused with guidance to use `mod fraction;`
- Stores numerator and denominator in `i64`; overflow stops execution, and the library does not widen values to larger numeric domains
- Reduces fractions and does not use floating-point rounding when operations fit; unlike SENS D12+, it does not preserve domain identities or implement D12/D24/D48/... widening