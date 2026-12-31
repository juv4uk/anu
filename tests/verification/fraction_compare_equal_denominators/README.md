# Fraction comparison example

`core.anu` contains arithmetic lemmas for the equal-denominator and exact-denominator-ratio comparison paths. The actual Anu fraction implementation is compared against `BigRational` in the rational benchmark's 27 exact-result cases.

Rattle verdict: `prove`. GitHub's pinned Rattle workflow built this target and proved both lemmas (run `52935359765`). A local `x86-model` attempt stopped before compiling the case with `RattleIntegers differs`; the pinned CI result confirms that this local toolchain mismatch did not reflect the proof outcome.