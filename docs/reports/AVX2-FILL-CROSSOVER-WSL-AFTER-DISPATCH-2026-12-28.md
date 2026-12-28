# AVX2 Fill Benchmark After Dispatch Hoisting: WSL i5-6400 (2026-12-28)

This is an exploratory WSL2 result, not the pinned physical-host measurement
required by [issue #69](https://github.com/juv4uk/anu/issues/69). It does not
select a portable AVX2 threshold.

## Environment and method

- Reported CPU: Intel Core i5-6400 @ 2.70 GHz; AVX2 exposed.
- Environment: Kali WSL2, kernel `6.18.58.1-microsoft-standard-WSL2`; the
  `hypervisor` flag was present. WSL exposed three virtual CPUs; the process was
  pinned to allowed CPU 0.
- Toolchain: Cargo `1.99.0-nightly (eb98b54bc 2026-08-11)` and rustc
  `1.99.0-nightly (d453bdd8f 2026-08-14)`.
- Compiler: generation-6 source with AVX2 feature detection hoisted to process
  startup and cached in reserved `r14d`.
- Command:
  `RUSTFLAGS=-Dwarnings taskset -c 0 cargo bench --locked --bench avx2_fill_crossover -- --samples 25 --warmups 5 --output target/avx2-fill-crossover-after-dispatch.csv`.
- The benchmark compared scalar `u32` `REP STOSD` fills with `i32` AVX2 fills
  over 23 lengths from 8 to 16,384 elements. It alternated execution order,
  verified generated instructions and output, and performed at least two
  million element writes or 512 fills per sample. Timings include process
  startup, the one-time feature check, and captured output.

The per-size min/median/max data is in
[`benches/results/avx2-fill-crossover-wsl-i5-6400-after-dispatch-2026-12-28.csv`](../../benches/results/avx2-fill-crossover-wsl-i5-6400-after-dispatch-2026-12-28.csv).
The earlier run with per-fill CPUID/XGETBV checks is documented in
[`AVX2-FILL-CROSSOVER-WSL-2026-12-28.md`](AVX2-FILL-CROSSOVER-WSL-2026-12-28.md).

## Result

AVX2 had a lower median on 21 of 23 measured lengths. At 8 elements, scalar was
15.008 ns/fill and AVX2 was 7.617 ns/fill (1.97x by the benchmark's
scalar/AVX2 ratio). At 2,048 elements, scalar was 363.115 ns and AVX2 was
375.923 ns; at 6,144 they were effectively tied at 846.289 ns and 846.680 ns.
At 16,384 elements, scalar was 2,233.008 ns and AVX2 was 1,897.463 ns (1.18x).
The benchmark reported AVX2 winning at the smallest measured size and next two;
the actual crossover is therefore below or outside this tested range, not
measured here. Large min/max spreads also show substantial timing noise.

This run confirms that per-fill CPUID/XGETBV overhead was avoidable in the WSL
measurement: detection now runs once before `main`, and fills branch on the
cached result. It does not isolate instruction throughput or establish the
physical i5-6400 crossover. Keep #69 open and repeat the pinned measurement on
the physical host before selecting a threshold.