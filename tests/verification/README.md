# Verification with Rattle

[Ukrainian version](README.uk.md)

This directory contains historical verification cases used to study which Anu-style contracts Rattle can prove. The Python translator and proof workflow have been removed; these cases are not run by the current Rust test suite.

The cases cover preconditions and postconditions, array bounds, division by zero, arithmetic overflow, calls between procedures, and loop invariants. Deliberately false or incomplete contracts are expected to be rejected with counterexamples.

A notable result: an agent-written queue passed 211 maze tests, but its `pop` procedure did not state the capacity bound needed to prove safe indexing in isolation. Adding `tail <= CAPACITY` made the procedure's contract sufficient for the proof.

**Limits:** the proof corpus covers small functions and explicit contracts. It does not prove the Anu compiler, and its historical results are not reproduced by the current test suite. Empty or contradictory preconditions can make a proof vacuous.
