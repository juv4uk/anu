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
AVX2-fill, and exact-rational smoke programs. This validates the PE self-hosting chain
after its Rust bootstrap; it does not provide a Rust-free Windows seed.

The 8-element guard means only that one 256-bit vector can be used; it is not a
measured performance crossover. The first native Windows 11 Anu benchmark on the
physical i5-6400 is recorded in
[`docs/reports/AVX2-FILL-CROSSOVER-WINDOWS-2026-12-28.md`](reports/AVX2-FILL-CROSSOVER-WINDOWS-2026-12-28.md)
with raw results in `benches/results/`. Windows reported no hypervisor, and AVX2
had lower medians for 19 of 23 sizes, but individual scalar wins and scheduling
outliers mean this single run does not establish a stable threshold or portable
speedup. This Windows PE run uses the Rust-hosted adapter, not the Linux
self-hosted generation-6 executable. It is separate from the CML target-profile
evidence in [issue #69](https://github.com/juv4uk/anu/issues/69); the remaining
Anu generation-6 evidence and follow-up are tracked in
[issue #780](https://github.com/juv4uk/anu/issues/780).

The AVX2 crossover harness also runs natively on Windows x86-64 and validates
the PE image and runtime output.

This milestone does not add general vector arithmetic, GPU execution, or
bare-metal execution. Windows PE builds still use the Rust-hosted compiler
fallback; the Windows backend is not part of the Linux self-hosting chain. WSL
results must be reported as WSL on the named host, not as native Linux
measurements.