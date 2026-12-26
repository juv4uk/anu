# Fractions Implementation Summary for Anu

[Ukrainian version](FRACTIONS-SUMMARY.uk.md)
## Overview
Unsuffixed numbers use exact rational semantics by default in the standard `anu.py` Rust backend. The fraction library stores each magnitude in 64 checked base-4096 `u12` limbs and stores the sign separately. Its logical signed width starts at 12 bits and doubles through 24, 48, 96, 192, 384, and 768 bits as normalized components need more range. The fixed capacity is 768 bits; exceeding it stops the program. This is bounded precision, not arbitrary precision or the SENS domain-preserving numeric ladder.

## Files Changed
- `lib/fraction.anu` - 12-bit input type, 12-bit magnitude limbs, arithmetic, exact decimal parsing, and decimal output
- `language/grammar.ebnf` - root-qualified `use crate::...` imports
- `docs/reference/language.md` and `docs/reference/language.uk.md` - module import rules
- `tools/core.py` and `tools/core_check.py` - default rational lowering and module loading
- `tests/core/09-checker.anu`, `tests/core/15-fraction.anu`, `tests/core/16-fraction-decimal.anu`, `tests/core/17-rational-default.anu`, `tests/core/18-fraction-type.anu`, and fraction semantic tests - regression coverage
- `docs/reports/FRACTIONS-SUMMARY.md` and `docs/reports/FRACTIONS-SUMMARY.uk.md` - this report

## Key Behavior
- `mod fraction;` imports the fraction library
- `fraction_new(i12_new(n), i12_new(d))` builds a reduced fraction; a zero denominator stops the program
- Unsuffixed literals such as `1`, `1/3`, and `0.125` are exact rational values by default; no `mod fraction;` import is required
- `+`, `-`, `*`, `/`, comparisons, and `println!` work on default rational values; explicitly typed integers retain checked fixed-width operations
- `fraction_from_decimal(input, length)` parses signed ASCII integer or decimal text from a 262144-byte buffer into an exact reduced fraction; malformed text and values beyond 768 bits stop the program
- `fraction_from_decimal` uses no floating-point arithmetic; for example, `0.125` parses as `1/8`
- Denominator always positive; sign carried by numerator
- `fraction_new(i12_new(2i16), i12_new(4i16))` → `1/2` (reduced at construction)
- `fraction_new(i12_new(3i16), i12_new(-6i16))` → `-1/2` (canonical form)
- `fraction_bits(r)` reports the logical tier from 12 through 768 bits; each tier doubles the previous one.
- `fraction_num_limb`, `fraction_den_limb`, and `fraction_sign` expose the magnitude limbs and sign for values wider than `i12`.
- `fraction_num` returns an `i12` and `fraction_den` returns a `u12`; they stop if the value needs more than that return type can hold.
- `fraction_is_int(r)` → true when den==1
- Fraction operations: `fraction_add`, `fraction_sub`, `fraction_mul`, `fraction_div`; checked intermediates or final magnitudes beyond 768 bits stop execution, even when a later reduction might fit
- Division by zero stops the program
- Comparisons: `fraction_eq`, `fraction_lt`, `fraction_le`, `fraction_gt`, `fraction_ge`
- `fraction_print(r)` outputs `n` (int) or `n/d` (fraction)
- `println!` works via `fraction_print`

## Tests
- `python run_tests.py` → exit 0, 0 failures; Stage 1 checker parity passed across 218 cases
- `python anu.py check tests/core/15-fraction.anu` → `ok`
- `python anu.py tests/core/17-rational-default.anu` → exact integer/decimal literals, mixed operations, and a large exact integer
- `python anu.py tests/core/18-fraction-type.anu` → the `Fraction` type is available in function signatures
- `python anu.py tests/semantics/5-fraction-width-limit.anu` → expected assertion at the 768-bit limit

## Design
- Library module pattern (like `mod bits_uN;`, `mod packed_u12x8;`)
- Decimal source literals are exact rational values. `fraction_from_decimal` remains available for parsing decimal bytes into the library type.
- `language/compiler.anu` and Rattle do not yet support default rational values; the self-hosted build command rejects them instead of generating integer results.
- Stores magnitudes in checked `u12` limbs; `i12` values are the input type and the sign is stored separately.
- Promotes logical signed widths by doubling from 12 up to a fixed maximum of 768 bits.
- Reduces fractions without floating-point rounding when operations fit; it does not preserve SENS domain identities or provide unbounded D12/D24/D48/... arithmetic.
