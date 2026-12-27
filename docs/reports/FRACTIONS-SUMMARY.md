# Historical Fractions Implementation Summary for Anu

[Ukrainian version](FRACTIONS-SUMMARY.uk.md)
## Current status

The standard CLI injects `lib/fraction.anu` as an internal module before
compilation. Unsuffixed integers and decimals use exact rational semantics for
arithmetic, comparisons, and printing; explicitly typed and suffixed integers
keep fixed-width behavior. The library stores magnitudes in dynamically growing
base-4096 `u12` limbs with no fixed bit-width limit. Values are limited by
available process memory. This does not implement the SENS domain-preserving
numeric ladder.
The old Python backend and its 218-case differential checks have been removed.

## Files Changed in the Historical Python Implementation
- `lib/fraction.anu` - 12-bit input type, 12-bit magnitude limbs, arithmetic, exact decimal parsing, and decimal output
- `language/grammar.ebnf` - root-qualified `use crate::...` imports
- `docs/reference/language.md` and `docs/reference/language.uk.md` - module import rules
- `tools/core.py` and `tools/core_check.py` - default rational lowering and module loading
- `tests/core/09-checker.anu`, `tests/core/15-fraction.anu`, `tests/core/16-fraction-decimal.anu`, `tests/core/17-rational-default.anu`, `tests/core/18-fraction-type.anu`, and fraction semantic tests - regression coverage
- `docs/reports/FRACTIONS-SUMMARY.md` and `docs/reports/FRACTIONS-SUMMARY.uk.md` - this report

## Library and default behavior
- `mod fraction;` imports the fraction library
- `fraction_new(i12_new(n), i12_new(d))` builds a reduced fraction; a zero denominator stops the program
- Unsuffixed literals such as `1`, `1/3`, and `0.125` are exact rational values by default; no `mod fraction;` import is required
- `+`, `-`, `*`, `/`, comparisons, and `println!` work on default rational values; explicitly typed integers retain checked fixed-width operations
- `fraction_from_decimal(input, length)` parses signed ASCII integer or decimal text into an exact reduced fraction; malformed text stops the program. Source files are limited to 262144 bytes, but computed values have no fixed bit-width limit.
- `fraction_from_decimal` uses no floating-point arithmetic; for example, `0.125` parses as `1/8`
- Denominator always positive; sign carried by numerator
- `fraction_new(i12_new(2i16), i12_new(4i16))` → `1/2` (reduced at construction)
- `fraction_new(i12_new(3i16), i12_new(-6i16))` → `-1/2` (canonical form)
- `fraction_bits(r)` reports the logical tier beginning at 12 bits; each tier doubles the previous one as the value grows.
- `fraction_num_limb`, `fraction_den_limb`, and `fraction_sign` expose the magnitude limbs and sign for values wider than `i12`.
- `fraction_num` returns an `i12` and `fraction_den` returns a `u12`; they stop if the value needs more than that return type can hold.
- `fraction_is_int(r)` → true when den==1
- Fraction operations: `fraction_add`, `fraction_sub`, `fraction_mul`, `fraction_div`; exact intermediates and results grow dynamically until available process memory is exhausted.
- Division by zero stops the program
- Comparisons: `fraction_eq`, `fraction_lt`, `fraction_le`, `fraction_gt`, `fraction_ge`
- `fraction_print(r)` outputs `n` (int) or `n/d` (fraction)
- `println!` uses inline fraction printing; `fraction_print` adds a newline

## Historical Tests

The former Python runner reported zero failures and Stage 1 checker parity on
218 cases. Its test commands and backend have been removed. Current Rust tests
cover exact default arithmetic, values wider than 64 bits, comparisons, function
arguments, and printing, but do not reproduce the historical 218-case parity.

## Historical Design
- Library module pattern (like `mod bits_uN;`, `mod packed_u12x8;`)
- The standard CLI injects the Anu fraction module so unsuffixed numeric literals use exact rational values.
- Stores magnitudes in checked `u12` limbs; `i12` values are the input type and the sign is stored separately.
- Promotes logical signed widths by doubling from 12 up to a fixed maximum of 768 bits.
- Reduces fractions without floating-point rounding when operations fit; it does not preserve SENS domain identities or provide unbounded D12/D24/D48/... arithmetic.
