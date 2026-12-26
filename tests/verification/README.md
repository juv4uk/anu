# Verification with Rattle

[Ukrainian version](README.uk.md)

This directory contains small verification cases used to study which Anu-style contracts Rattle can prove. The workflow is an experiment, not part of the language implementation: [rattle-proofs.yml](../../.github/workflows/rattle-proofs.yml).

The cases cover preconditions and postconditions, array bounds, division by zero, arithmetic overflow, calls between procedures, and loop invariants. Deliberately false or incomplete contracts are expected to be rejected with counterexamples.

A notable result: an agent-written queue passed 211 maze tests, but its `pop` procedure did not state the capacity bound needed to prove safe indexing in isolation. Adding `tail <= CAPACITY` made the procedure's contract sufficient for the proof.

**Limits:** the proof corpus covers small functions and explicit contracts. It does not prove the Anu compiler, and it does not establish that every program property is captured by the current contract translator. Empty or contradictory preconditions can make a proof vacuous, so the workflow checks for a witness before treating a green result as verified.
