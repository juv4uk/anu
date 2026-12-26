# Rattle validation notes

[Ukrainian version](RATTLE-VALIDATION.uk.md)

This document records a local validation experiment. It does not claim that the upstream Rattle compiler is owned by this repository.

The compiler is an upstream work (Copyright 2026 Anthropic PBC, Apache-2.0). The experiment checks an artifact built by AHAPXICT through the owner's fork at <https://github.com/juv4uk/rattle>. The artifact is stored in `sens/compiler/external/rattle`.

## Run an example

Linux x86-64 only. From this directory, run:

```sh
bash ../scripts/rattle.sh ../examples/rattle/hello.rt
```

The build runs without proof checking, so start the source file with `#![dialect(Rust)]`.

## Observed results

The experiment script is `../scripts/verify-rattle.sh`; its complete output is `evidence/rattle-validation-2026-12-23.txt`.

| Claim | Observation |
|---|---|
| Memory errors are rejected during compilation | Yes; all five examples were rejected. |
| Rebuild takes less than 100 ms | Yes; 6–11 ms for a tiny program. |
| Generated program speed | Sieve: 2.6 s with `-O3`, versus 2.3 s with `gcc -O3 -march=native`. |
| No proof and no `dialect(Rust)` | No runtime protection: out-of-bounds reads/writes and overflow pass silently. |
| No proof with `dialect(Rust)` | All three cases stop with a panic. |

Timings on this machine vary. An earlier run was 5.7 s versus 5.9 s; a third run was 2.3 s versus 3.4 s in Rattle's favor. The supported conclusion is only that the results are of the same order as GCC.

The fork's CI run at <https://github.com/juv4uk/rattle/actions/runs/51300489145> proved two true claims (282 s and 3 s) and rejected one false claim.

Not checked: build-speed comparison with `rustc`, large demonstrations (zlib, ray tracer, Mathlib translation), and upstream standard-library components marked as unproved.

## Experimental `Checked` dialect

This uses native Rattle with one option enabled: operations are checked at runtime. The patch `../scripts/dialect-checked.patch` changes upstream file `rattle/compiler/resolve/src/collect/options.rt`. The upstream work is Copyright 2026 Anthropic PBC, Apache-2.0; the changed line is marked `Modified`.

```sh
bash ../scripts/checked.sh ../examples/rattle/trap.rt
```

The first run builds the compiler (about four minutes on the tested machine); later runs take seconds. A local `rattle` checkout and `stage1/stage1.tar.zst` from `sens/compiler/external/rattle` are required, together with the fork checkout.

Checked on 23 December 2026, without proof checking:

| Example | `dialect(Rattle)` | `dialect(Checked)` |
|---|---|---|
| Out-of-bounds read | Silently reads an unrelated value | Panic |
| Out-of-bounds write | Silently overwrites a neighbor | Panic |
| `u8` overflow | `0` | Panic |
| Division by zero | CPU signal without a message | Panic with an explanation |

Native Rattle still rejects discarded values without `Drop` and two mutable references to the same value.

## Limits

This is the first bootstrap stage, without the optimizer or proof checker. The dialect was not tested in proof-checked mode. The compiler itself is not proved.
