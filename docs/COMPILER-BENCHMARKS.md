# Compiler benchmarks

[Ukrainian version](COMPILER-BENCHMARKS.uk.md)

The compiler comparison benchmark measures Anu, `rustc`, and Rattle on the same small programs. It is a local investigation tool, not a correctness proof or a CI performance gate. Timing results are noisy and are useful only when runs use the same host, toolchain revisions, and conditions.

## Run

Run on Linux x86-64 with the pinned Rattle compiler and library configured:

```sh
cargo build --release --locked --bin anu
RATTLE_COMPILER="$HOME/.local/bin/rattle" RATTLE_LIBRARY="$HOME/.local/share/rattle/source-c735baaf/rattle/library" cargo bench --locked --bench compiler_comparison -- --samples 5 --output target/compiler-benchmark.csv
```

The benchmark needs `RATTLE_COMPILER` and `RATTLE_LIBRARY`. It finds the release `anu` binary at `target/release/anu` (or `CARGO_TARGET_DIR/release/anu`); set `ANU_BENCH_COMPILER` to override that path. `RUSTC` selects the Rust compiler and defaults to Cargo's compiler setting. The default sample count is 5; `--samples` accepts 1 through 100. `--output` writes a CSV file and the same CSV is also printed to stdout. A human-readable PASS line for each workload/compiler pair, with median and min/max times, executable size, and output-validation status, is printed to stderr; the CSV stays machine-readable on stdout.

## Workloads and measurements

- `integer_loop` runs 500,000 typed integer arithmetic iterations.
- `power_of_two_remainder` runs 500,000 typed iterations with remainder by 256.
- `runtime_remainder` uses the same loop and divisor value through a variable, providing a control for the literal-divisor optimization.
- `power_of_two_multiply` and `runtime_multiply` compare multiplication by literal 256 with the same factor held in a variable.
- `wide_power_of_two_remainder` and `wide_runtime_remainder` repeat that comparison with 64-bit `usize` values to measure wide remainder code generation.
- `array_walk` traverses a fixed 16-element array 500,000 times.
- `function_calls` performs 500,000 typed function calls with arithmetic and a branch.
- `many_functions` generates and compiles a program containing 128 functions. The harness runs each output once to validate it, but does not time this workload's runtime; its runtime columns are empty.

All three compilers receive the same Anu/Rust-compatible program text, except for file extensions and Rattle's required dialect declaration. The workloads use explicit `u32` or `usize` values, so these numbers measure the shared fixed-width integer subset, not Anu's default rational arithmetic.

Before timing, the harness builds and runs each compiler's output and requires successful exits, empty runtime stderr, and identical stdout. Timed compilation uses a fresh output path for every sample. Compilation time includes process startup and file I/O. Runtime time includes executable startup and captured output; it is not an isolated instruction-throughput measurement. Results report min, median, and max for each phase plus executable size.

`rustc-o0` uses `-C opt-level=0` as the closest baseline to the current Anu code generator. `rustc-o3` is an optimized reference point. Rattle uses the same invocation as the existing comparison test, with its normal defaults. These configurations are not identical; compare trends within a compiler first, and treat cross-compiler timings as diagnostic rather than definitive.

The Linux CI job runs this benchmark as a diagnostic, not as a performance gate, because shared-runner timing is too noisy for reliable thresholds. CI logs include the human-readable summary and uploads the CSV as a workflow artifact for 14 days. Keep the CSV with the tested commit, Rust/Rattle revisions, and host details when investigating a compiler change.
