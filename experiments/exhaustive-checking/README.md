<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

# Exhaustive checking

[Ukrainian version](README.uk.md)

For a finite input domain, checking every possible input can establish the stated property without an external theorem prover. These Anu programs use loops and `assert!` to enumerate all inputs.

## Recorded checks

| Program | Property checked | Inputs | Measured time including compilation |
|---|---|---:|---:|
| `integer-square-root-d24` | Integer square root for every D24 number | 16,777,216 | 1.0 s |
| `multiplication-d12` | Shift-based multiplication against the processor for every D12 pair | 16,777,216 | 1.7 s |
| `addition-d12` | Bitwise addition against the processor for every D12 pair and carry bit | 33,554,432 | 1.5 s |

Times were measured once on 2026-12-26 on a typical home computer. The Python
runner has been removed; these measurements are historical and are not
reproduced by the current Rust test suite.

## Limits

The result establishes that the particular compiled program satisfies its written assertion over the enumerated domain. It still relies on the compiler and processor being correct. The multiplication and addition checks cover only the stated non-negative finite domains.

Scaling from D12/D24 building blocks to wider arithmetic needs an additional proof that combining two halves preserves correctness. That doubling step has not yet been proved; [Rattle verification cases](../../tests/verification/README.md) or a written proof could cover it.
