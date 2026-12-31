# Fraction comparison example

`core.anu` contains arithmetic lemmas for the equal-denominator and exact-denominator-ratio comparison paths. The actual Anu fraction implementation is compared against `BigRational` in the rational benchmark's 27 exact-result cases.

Rattle verdict: `not_checked`. The pinned Rattle compiler (`c735baaf8030a3118e87fad207e5935c9be24013`) and its matching source were installed and used with the local `x86-model`. Bazel stopped in `@@rattle+//bazel:checked_logic` before compiling this case, reporting `this compiler was built with another logic; RattleIntegers differs`. No proof or counterexample was produced, so this is an environment/toolchain mismatch, not a result about the example.