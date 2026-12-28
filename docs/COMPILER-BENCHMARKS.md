# Compiler benchmarks

[Ukrainian version](COMPILER-BENCHMARKS.uk.md)

The compiler comparison benchmark measures the Anu CLI, the Anu seed and self-hosted generations, `rustc`, and Rattle on the same small programs. It is a local investigation tool, not a correctness proof or a CI performance gate. Timing results are noisy and are useful only when runs use the same host, toolchain revisions, and conditions.

Windows x86-64 with PowerShell is the primary local development platform. This
benchmark is a separate Linux x86-64 research check and is not required for normal
Windows builds or tests; see the [Windows development guide](WINDOWS-DEVELOPMENT.md).

## Run

Run on Linux x86-64. The helper downloads the compiler from the pinned `anu-rattle` release and extracts its library from `rattle-source`:

```bash
source scripts/rattle-toolchain.sh
anu_rattle_toolchain "$PWD"
cargo build --release --locked --bin anu
cargo bench --locked --bench compiler_comparison -- --samples 5 --warmups 1 --output target/compiler-benchmark.csv
```

The benchmark needs `RATTLE_COMPILER` and `RATTLE_LIBRARY`. It finds the release `anu` binary at `target/release/anu` (or `CARGO_TARGET_DIR/release/anu`); set `ANU_BENCH_COMPILER` to override that path. `build.rs` supplies the seed and generation 1–6 compiler paths during a native Linux x86-64 Cargo build. `RUSTC` selects the Rust compiler and defaults to Cargo's compiler setting. The default is 5 measured samples and 1 warmup; `--samples` accepts 1 through 100 and `--warmups` accepts 0 through 20. `--output` writes a CSV file and the same CSV is also printed to stdout. Human-readable PASS lines include compiler speedups against `rustc -O0`, `rustc -O3`, and Rattle, runtime speedups, and binary-size ratios; the CSV contains the underlying medians, min/max ranges, configuration, and ratios.

## AVX2 fill crossover

Run the dedicated benchmark on the target Linux x86-64 host. Pin it to one CPU
from the process's allowed CPU list when possible; replace `0` below if CPU 0 is
not allowed:

```sh
taskset -c 0 cargo bench --locked --bench avx2_fill_crossover -- --samples 25 --warmups 5 --output target/avx2-fill-crossover.csv
```

The harness compiles equal-size repeated fills with generation 6: `u32` uses
the scalar `REP STOSD` path, while `i32` uses the AVX2 path. Programs with an
AVX2 fill check CPU/OS features once at process startup and use the cached result
for each fill. It measures lengths from 8 through 16,384 elements,
alternates execution order, verifies the emitted instruction sequences and
program output, and reports median/min/max nanoseconds per fill. Each sample
performs at least two million element writes (or 512 fills). Timings include
process startup, the one-time feature check, and captured output; this is a
generated-code end-to-end microbenchmark, not an isolated instruction
measurement. A candidate crossover is the first of three consecutive measured
sizes where AVX2 beats the scalar control. If that window starts at the smallest
tested size, the crossover is below or outside the measured range, not a
measured threshold. Do not treat noisy timing as a portable threshold or CI
performance gate. WSL reports must identify the virtualized host and must not
be described as bare-metal Linux measurements.

The WSL measurement before startup dispatch was documented in
[`docs/reports/AVX2-FILL-CROSSOVER-WSL-2026-12-28.md`](reports/AVX2-FILL-CROSSOVER-WSL-2026-12-28.md),
with its raw CSV in `benches/results/`. The follow-up after the dispatch change
is documented in
[`docs/reports/AVX2-FILL-CROSSOVER-WSL-AFTER-DISPATCH-2026-12-28.md`](reports/AVX2-FILL-CROSSOVER-WSL-AFTER-DISPATCH-2026-12-28.md).
Neither run establishes the physical-host crossover required by issue #69.

## Workloads and measurements

- `integer_loop` runs 500,000 typed integer arithmetic iterations.
- `power_of_two_remainder` runs 500,000 typed iterations with remainder by 256.
- `runtime_remainder` uses the same loop and divisor value through a variable, providing a control for the literal-divisor optimization.
- `power_of_two_multiply` and `runtime_multiply` compare multiplication by literal 256 with the same factor held in a variable.
- `wide_power_of_two_remainder` and `wide_runtime_remainder` repeat that comparison with 64-bit `usize` values to measure wide remainder code generation.
- `array_walk` traverses a fixed 16-element array 500,000 times.
- `function_calls` performs 500,000 typed function calls with arithmetic and a branch.
- `nested_loop` runs two nested loops with 160,000 inner iterations.
- `struct_array_walk` traverses an array of four structures 500,000 times.
- `many_functions_32`, `many_functions_64`, and `many_functions_128` generate and compile programs of increasing function count. The harness validates every output, but does not time these workloads' runtime; their runtime columns are empty.

All compilers receive the same Anu/Rust-compatible program text, except for file extensions and Rattle's required dialect declaration. The workloads use explicit `u32` or `usize` values, so these numbers measure the shared fixed-width integer subset, not Anu's default rational arithmetic. The raw Anu seed and generation compilers read source on stdin and emit ELF bytes on stdout; the CLI configuration additionally measures CLI and file-handling overhead.

The harness performs configurable warmups, rotates compiler order across warmups and samples, and validates every output by running it outside the timed interval. A successful exit, empty runtime stderr, and the exact expected stdout are required. Timed compilation uses a fresh output path for every sample. Compilation time includes process startup and file I/O. Runtime time includes executable startup and captured output; it is not an isolated instruction-throughput measurement. Results report min, median, and max for each phase plus executable size. Speedup is baseline median divided by the measured median, so values above 1 mean the measured compiler is faster; binary-size ratios use the same orientation, so values above 1 mean the measured executable is smaller.

The eleven configurations are `anu-cli`, `anu-seed`, `anu-stage1` through `anu-stage6`, `rustc-o0`, `rustc-o3`, and `rattle`. `rustc-o0` uses `-C opt-level=0` as the closest baseline to the current Anu code generator. `rustc-o3` is an optimized reference point. Rattle uses the same invocation as the existing comparison test, with proof checking disabled and its normal defaults. These configurations are not identical; compare trends within a compiler first, and treat cross-compiler timings as diagnostic rather than definitive. In particular, compare raw Anu generations to external compilers for compiler timing, and read `anu-cli` as an end-to-end CLI measurement.

The Linux CI job runs this benchmark as a diagnostic, not as a performance gate, because shared-runner timing is too noisy for reliable thresholds. CI logs include the human-readable summary and uploads the CSV as a workflow artifact for 14 days. Keep the CSV with the tested commit, Rust/Rattle revisions, and host details when investigating a compiler change.
