# Verification with Rattle

[Ukrainian version](README.uk.md)

This directory contains Rattle contracts used to check which properties can be proved or refuted. The Linux `Linux check` workflow runs the Bazel proof runner in its `proofs` job. Cases with complete witness evidence run through pinned Rattle, while missing-witness cases explicitly marked `not_checked` are classified before the Bazel build. Historical cases without a Bazel target are not automated. The `expected` file accepts `prove`, `reject`, or `not_checked`.

A local run expects the pinned `juv4uk/anu-rattle` checkout at `rattle-source`. For a fresh checkout, clone `https://github.com/juv4uk/anu-rattle.git` and check out `c735baaf8030a3118e87fad207e5935c9be24013`. Then run `source scripts/rattle-toolchain.sh; anu_rattle_toolchain "$PWD"`; it downloads the matching SHA-256-verified compiler release, extracts the pinned source revision, and installs the compiler at `rattle-source/rattle/build/rattle` without replacing a mismatched existing file. This is the same proof path used by CI. The separate Linux differential comparison uses `--unproved` and does not discharge contracts.

The cases cover preconditions and postconditions, array bounds, division by zero, arithmetic overflow, calls between procedures, and loop invariants. `write_file_bounds` proves only the arithmetic bound on remaining bytes after a partial write; it does not model file-system calls or their side effects. Every function with `requires` must have a `witness_<function>` in its source. Its body must be one direct call with concrete arguments, and Rattle must prove that call before the case can be marked `prove`. Missing or unsupported evidence blocks a `prove` expectation; a case explicitly expected as `not_checked` reports that status. A witness call Rattle cannot prove never counts as a proof. Cases marked `reject` must fail with an explicit counterexample; unsupported or infrastructure failures are not accepted as rejections.

A notable result: an agent-written queue passed 211 maze tests, but its `pop` procedure did not state the capacity bound needed to prove safe indexing in isolation. Adding `tail <= CAPACITY` made the procedure's contract sufficient for the proof.

**Limits:** the proof corpus covers small functions and explicit contracts. A proved witness shows one concrete call satisfying all requirements together, relative to Rattle's contracts; it does not establish all program behavior or prove the Anu compiler. The `contradictory_requires` regression must be `not_checked`, not `prove`.
