# Native Windows AVX2 Fill Crossover Report

## Host and method

- Date: 2026-12-28.
- Host: Gigabyte H170-Gaming 3, Intel Core i5-6400, 4 cores and 4 logical CPUs.
- OS: Windows 11 Pro, build 26300.
- `Win32_ComputerSystem.HypervisorPresent`: `False`.
- The benchmark detected AVX2. CPU affinity was not pinned.
- The Windows path built PE executables through the Rust-hosted `anu.exe` CLI and ran the scalar `u32` and guarded AVX2 `i32` fill programs. This measures the Windows PE backend, not the Linux self-hosted generation-6 executable.
- Each of 23 array sizes used 5 warmups and 25 samples. A sample performs at least 2,000,000 element writes or 512 fills. Timing includes starting the generated executable and checking its output; it is not an isolated instruction-throughput measurement.

## Results

AVX2 plus dispatch had a lower median time for 19 of 23 sizes. At 8 elements, scalar measured 69.356 ns/fill and AVX2 measured 56.226 ns/fill (1.234x scalar/AVX2). At 16,384 elements, the medians were 12,600.977 and 11,676.953 ns/fill respectively (1.079x).

There is no stable scalar-to-AVX2 crossover in this run: AVX2 already wins at the smallest measured size, but scalar is slightly faster at 1,024, 2,048, 3,072, and 8,192 elements. Large maximum-to-median gaps also show scheduling noise (for example, scalar at 4,096 elements). Do not use this one run to change the dispatch threshold or claim a general speedup.

Scope: this is Anu Windows PE backend evidence, not the CML target-profile evidence requested by [issue #69](https://github.com/juv4uk/anu/issues/69). It does not change the dispatch policy; Anu generation-6 follow-up is tracked in [issue #780](https://github.com/juv4uk/anu/issues/780).

Raw results: [`benches/results/avx2-fill-crossover-windows-i5-6400-2026-12-28.csv`](../../benches/results/avx2-fill-crossover-windows-i5-6400-2026-12-28.csv).

Reproduce on Windows x86-64 from the repository root:

```powershell
cargo build --release --locked --bin anu
$targetDirectory = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { '.\target' }
$env:ANU_BENCH_COMPILER = (Resolve-Path (Join-Path $targetDirectory 'release\anu.exe')).Path
cargo bench --locked --bench avx2_fill_crossover -- --samples 25 --warmups 5 --output target\avx2-fill-crossover-windows.csv
```
