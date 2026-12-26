# Fractions Implementation Summary for Anu

[Ukrainian version](FRACTIONS-SUMMARY.uk.md)
## Overview
The Anu fraction library stores reduced numerators and denominators as `i64`. Each fraction also tracks a logical width tier that starts at 12 bits and doubles to 24, 48, or 96 when its normalized components exceed the corresponding signed range. Arithmetic keeps the wider input tier and promotes the result when needed; component storage and arithmetic remain limited to `i64`, so this is not arbitrary-precision arithmetic or the SENS domain-preserving numeric ladder.

## Files Created
- `lib/drib.anu` - Drib library module with full fraction API
- `tests/core/15-drib.anu` - Example/test demonstrating all operations
- `tests/semantics/4-drib-zero-denominator.anu` - Zero denominator test
- `tests/semantics/4-drib-division-by-zero.anu` - Division by zero test

## Files Modified
- `../reference/language.uk.md` - Ukrainian documentation (fractions section added)
- `../reference/language.md` - English documentation (fractions section added)
- `docs/CORE.md` - Contents table updated with fractions example
- `tools/core_check.py` - Error messages updated to reference `mod drib`
- `tests/core/09-checker.anu` - Self-hosted checker messages updated
- `testy.py` - Habit messages updated, example count 14

## Key Behavior
- `mod drib;` imports the fraction library
- `drib_new(n, d)` builds reduced fraction; den==0 stops program
- Denominator always positive; sign carried by numerator
- `drib_new(2, 4)` → `1/2` (reduced at construction)
- `drib_new(3, -6)` → `-1/2` (canonical form)
- `drib_bits(r)` reports the logical tier: 12, 24, 48, or 96; a tier does not change the `i64` storage representation.
- `drib_is_int(r)` → true when den==1
- Fraction operations: `drib_add`, `drib_sub`, `drib_mul`, `drib_div`; values and intermediate calculations are limited by `i64`, so overflow stops execution even when the mathematically reduced result might fit
- Division by zero stops the program
- Comparisons: `drib_eq`, `drib_lt`, `drib_le`, `drib_gt`, `drib_ge`
- `drib_print(r)` outputs `n` (int) or `n/d` (fraction)
- `println!` works via `drib_print`

## Tests
- `python testy.py` → exit 0, 0 failures
- `python anu.py check tests/core/15-drib.anu` → ok with correct output
- `python anu.py tests/core/15-drib.anu` → runs and prints correct values

## Design
- Library module pattern (like `mod bits_uN;`, `mod packed_u12x8;`)
- No float literals; `1.5` still refused with guidance to use `mod drib;`
- Stores numerator and denominator in `i64`; arithmetic overflow stops execution.
- Tracks logical width tiers 12, 24, 48, and 96, but does not change the `i64` storage representation or support values beyond `i64`.
- Reduces fractions without floating-point rounding when operations fit; it does not preserve SENS domain identities or implement arbitrary-precision D12/D24/D48/... arithmetic.