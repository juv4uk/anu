# Anu generation 6: Skylake AVX2

[Ukrainian version](GENERATION-6.uk.md)

## Contract

Generation 6 is the sixth reproducible output of the Anu self-hosting chain. It
adds one x86-64 code-generation specialization; it does not change Anu syntax,
numeric rules, array values, or program results.

The named hardware profile is the owner's Intel Core i5-6400 (Skylake, family
6/model 94/stepping 3, CPUID signature `0x506E3`). The compiler does not assume
that every generated program runs on this CPU. It emits both an AVX2 path and a
scalar fallback, then selects at runtime.

## Specialized operation

If a program contains an `i32` array initialization with at least eight
elements, the generated Linux or Windows x86-64 program checks CPU features once
at process startup. Each qualifying initialization then branches on the cached
result:

1. Checks that CPUID leaf 7 exists.
2. Checks the CPUID leaf 1 `OSXSAVE` and `AVX` bits before executing `XGETBV`.
3. Checks that XCR0 enables both XMM and YMM state.
4. Checks the CPUID leaf 7 `AVX2` bit.
5. Broadcasts the value to a YMM register, writes eight elements per loop with
   unaligned AVX2 stores, and writes any remaining elements with scalar stores.
6. Executes `VZEROUPPER` before returning to ordinary generated code.

If any check fails, the program uses the existing scalar `REP STOSD` path. The
detected result is cached in reserved register `r14d`; individual fills do not
execute CPUID or `XGETBV`. The array is initialized identically on either path.
Other element types and arrays shorter than one YMM vector keep their existing
scalar implementation. This is ordinary x86-64 user-space code: it does not
access physical memory, firmware, GPU registers, or privileged CPU state.

The compiler also specializes its existing by-value copy of fixed-size `i32`
arrays when they have at least eight elements. It copies eight elements per YMM
iteration with `VMOVDQU`, copies remaining bytes with scalar `REP MOVSB`, and
executes `VZEROUPPER`. This path uses the same cached AVX2 flag; the scalar
fallback copies the same bytes and does not change Anu value semantics.

## Build and verification

On native Linux x86-64, `build.rs` builds generations 1 through 7 from the
checked-in seed. The seed and all seven generations must be byte-for-byte equal.
The build then compiles and runs a 17-element `i32` fill fixture with generation
7. `cargo test` checks the generated instruction sequence and result on Linux
ELF and Windows PE; Windows CI runs the native PE fixture. The Rust-free
bootstrap runs the same fixture. Linux CI installs `qemu-user` and runs the ELF
with AVX/AVX2 disabled to verify the scalar fallback.

On Windows x86-64, a separate regression uses the Cargo-built Rust host as the PE
bootstrap compiler, then requires self-hosted PE generations 1 through 7 to be
byte-for-byte identical. Generation seven must compile and run control-flow, array,
AVX2-fill, AVX2 array-copy, and exact-rational smoke programs. This validates the PE
self-hosting chain after its Rust bootstrap; it does not provide a Rust-free Windows seed.

The 8-element guard means only that one 256-bit vector can be used; it is not a
measured performance crossover. The original and three affinity-pinned native
Windows 11 Anu runs on the physical i5-6400 are reported in
[`docs/reports/AVX2-FILL-CROSSOVER-PINNED-2026-12-28.md`](reports/AVX2-FILL-CROSSOVER-PINNED-2026-12-28.md)
with raw results in `benches/results/`. Windows reported no hypervisor. In the three
pinned runs AVX2 had lower medians for 15/23, 14/23, and 17/23 sizes. The winner
changed for 11/23, 11/23, and 6/23 sizes in pairwise run comparisons; only 7 sizes
consistently favored AVX2, 2 consistently favored scalar, and 14 were mixed.
Affinity prevents CPU migration but does not reserve a core from other Windows
work. These results do not establish a stable threshold or portable speedup, so the
8-element vector-width guard is unchanged.
This Windows PE run uses the Rust-hosted adapter, not the Linux
self-hosted generation-6 executable. It is separate from the CML target-profile
evidence in [issue #69](https://github.com/juv4uk/anu/issues/69); the remaining
Anu generation-6 evidence and follow-up are tracked in
[issue #780](https://github.com/juv4uk/anu/issues/780).

`benches/avx2_array_copy_crossover.anu` is the array-copy benchmark written in
Anu. It uses the `system::pin_cpu`, `system::ticks`, `system::tick_hz`, and
`system::avx2` compiler intrinsics; no Rust benchmark harness is involved. It
compares repeated by-value `i32` array copies using the guarded AVX2 path with a
`u32` scalar control at 8, 512, and 16,384 elements. Each size has two warmups
and five timed samples; the program checks exact results on every run and prints
CSV with min, median, and max nanoseconds per copy. The timed interval excludes
process startup and output handling. Run it with `cargo run --locked -- run
benches\avx2_array_copy_crossover.anu`; the current Windows i5-6400 result is
recorded in
[`docs/reports/AVX2-ARRAY-COPY-ANU-WINDOWS-2026-12-28.md`](reports/AVX2-ARRAY-COPY-ANU-WINDOWS-2026-12-28.md).
The earlier 23-size process-per-sample Rust harness remains historical evidence
in [`docs/reports/AVX2-ARRAY-COPY-CROSSOVER-WINDOWS-2026-12-28.md`](reports/AVX2-ARRAY-COPY-CROSSOVER-WINDOWS-2026-12-28.md).
Neither run changes the eight-element vector-width guard or establishes a stable
crossover threshold.

## Isolated sm_61 GPU experiment

`src/gpu_sm61.rs` is a standalone host-side experiment for element-wise `u32`
XOR. It dynamically loads the CUDA driver (`nvcuda.dll` from System32 on Windows
or `libcuda.so.1` on Linux) and does not link to the CUDA Toolkit. The embedded
PTX source in `language/gpu_xor_sm61.ptx` targets `.target sm_61` and checks each
thread's bounds. The dispatcher uses a compatible device only after driver
initialization and compute-capability detection; missing drivers or symbols,
unsupported devices, and CUDA errors return the scalar CPU result.

On the owner's Windows host, the driver reported a GTX 1050 Ti at compute
capability 6.1 with driver 582.78. The integration test executed 4,099 elements
on device 0 and matched the scalar result; a separate injected-unavailable test
verified CPU fallback. This module is not connected to Anu language semantics
or automatic program offload. It does not access GPU registers, physical memory,
firmware, or the framebuffer. GPU execution remains an independent experimental
backend with its own runtime gate and tests.

This milestone does not add general vector arithmetic, automatic GPU offload,
or bare-metal execution. Windows PE builds still use the Rust-hosted compiler
fallback; the Windows backend is not part of the Linux self-hosting chain. WSL
results must be reported as WSL on the named host, not as native Linux
measurements.