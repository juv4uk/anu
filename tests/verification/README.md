# Verification with Rattle

[Ukrainian version](README.uk.md)

This directory contains Rattle contracts used to check which properties can be proved or refuted. Linux CI runs every case with a `BUILD.bazel` target through pinned Rattle with `bash scripts/run-rattle-proofs.sh`; historical cases without a Bazel target are not automated yet.

A local run expects the pinned Rattle checkout at `rattle-source/rattle` and the verified compiler at `rattle-source/rattle/build/rattle`. CI checks out the pinned source commit and copies the SHA-256-verified release compiler to that path.

The cases cover preconditions and postconditions, array bounds, division by zero, arithmetic overflow, calls between procedures, and loop invariants. Cases marked `prove` must build successfully; cases marked `reject` must fail with an explicit counterexample. An unsupported or infrastructure failure is not accepted as a rejection.

A notable result: an agent-written queue passed 211 maze tests, but its `pop` procedure did not state the capacity bound needed to prove safe indexing in isolation. Adding `tail <= CAPACITY` made the procedure's contract sufficient for the proof.

**Limits:** the proof corpus covers small functions and explicit contracts. It does not prove the Anu compiler. Empty or contradictory preconditions can make a proof vacuous.
