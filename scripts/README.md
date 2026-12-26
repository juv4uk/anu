# Shell scripts

[Ukrainian version](README.uk.md)

These scripts support optional Rattle experiments on Linux x86-64 (or WSL).

- `rattle.sh` builds and runs one Rattle source file without proof checking.
- `checked.sh` builds and runs a source file with the experimental checked dialect.
- `verify-rattle.sh` runs the focused memory-safety and runtime-behavior validation suite.
- `dialect-checked.patch` is the small, explicitly marked patch used by the checked-dialect bootstrap.

The scripts expect the Rattle fork and the compiler artifact in the sibling repository layout documented in [the validation notes](../research/RATTLE-VALIDATION.md).