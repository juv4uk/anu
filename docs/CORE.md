<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

# Anu: Wirth-style small core

[Ukrainian version](CORE.uk.md)

## Documentation language

English is the primary language for Anu project documentation and AI-agent work. The language reference is [reference/language.md](reference/language.md), with its complete Ukrainian counterpart at [reference/language.uk.md](reference/language.uk.md). New and substantially revised technical documents and tasks must provide English first and Ukrainian second.

This communication policy does not define or change the Anu programming-language syntax or alphabet. It does not permit Ukrainian transliteration or Latinized Anu syntax. Such changes require the owner's explicit decision. See the [repository language policy](LANGUAGE-POLICY.md).

## Project

The name is Sanskrit अणु, meaning the smallest thing or atom (and sounding like “A nu!”). The command-line entry point is the Rust binary \`anu\`.

Anu uses a small Rust-like syntax, but its default numeric semantics are exact rational values and differ from Rust. This report and the language decisions define the intended language. The EBNF formalizes only the shared Rattle core; it does not cover every form currently accepted by the compiler ([ADR-007](decisions/2026-12-23-rattle-core-subset.md)). The project began from the “Rattle Core” direction in AHAPXICT's research in ecosystem.

Status: draft.

- **Meaning of each construct:** [reference/language.md](reference/language.md).
- **Shared-core syntax:** [../language/grammar.ebnf](../language/grammar.ebnf). Compiler-specific forms are documented in the language reference and tested under `tests/core/`; a complete EBNF for every compiler-supported form is not maintained yet.

## Self-description

The Anu CLI's `anu help` gives a compact language overview, a runnable exact-rational example, and the CLI commands. The EBNF covers the shared Rattle core; the language reference and executable fixtures document additional compiler-supported forms.

\`\`\`powershell
anu help
\`\`\`

Check a program without running it with \`anu check program.anu\`. Diagnostics report a source line and byte column; recognized contract annotations and checked return-type mismatches also include targeted guidance. Type checking remains partial, so a successful check is not a guarantee that every semantic error is diagnosed. Exit code 0 means success; nonzero means the compiler rejected the program or could not complete the command.

The Rust compiler reports diagnostics in English. The former Python reference tools have been removed; the compiler and \`cargo test\` use the Rust toolchain.

## Supported host platforms and CLI commands

Windows x86-64 is the primary development and required test platform. Run the normal CLI, build, and test workflow natively from PowerShell; WSL is not required. Linux x86-64 remains a supported release target with a platform-specific self-hosting build. Native x86-64 builds emit Windows PE on Windows and Linux ELF on Linux. See the [Windows development guide](WINDOWS-DEVELOPMENT.md).

| Host | `check` | `build` | `run` | Backend and prerequisites |
|---|---|---|---|---|
| Windows x86-64 | Covered by Windows CI tests. | Covered by Windows CI; emits a native x86-64 PE executable. | Covered by Windows integration tests; executes the PE natively. | Rust and Cargo are required. Windows uses the Rust-hosted compiler backend, which emits PE32+ and supports console I/O, exact rational arithmetic, `system::argument_count`, and `system::argument_byte`; Windows arguments are converted from UTF-16 to UTF-8 bytes. |
| Native Linux x86-64 | The Linux release workflow builds and smoke-checks the CLI. | The Linux release workflow emits a Linux x86-64 ELF. | The packaged ELF is smoke-run natively during release packaging. | Rust and Cargo are required for the standard CLI. The native build uses the checked-in Linux seed, builds self-hosted generations 1–7, and embeds generation 7. This is a platform-specific release path, not the required general test runner. |

The required Anu test and comparison workflow runs on Windows x86-64. Linux release packaging remains a separate Linux build check; other host platforms, architectures, and cross-target outputs are not claimed as supported. See the [CI workflow](../.github/workflows/rattle-core.yml) and the [production-readiness roadmap (#772)](https://github.com/juv4uk/anu/issues/772).

### Token cost of diagnostic language

Measured on 2026-12-24 with the Qwen2.5-Coder tokenizer. Claude uses a different tokenizer, so its counts may differ.

| Item | Ukrainian | English | Difference |
|---|---:|---:|---:|
| All hints | 848 | 569 | 1.49× |
| 29 full rejection messages | 1773 | 1271 | 1.39× |
| Code without comments: transliterated names vs English names | 11836 | 10739 | 1.10× |

English diagnostics contain slightly more characters. The extra token cost comes from Cyrillic. The complete description (\`--describe\`, including grammar, library, and examples) used 7523 Ukrainian tokens and 5950 English tokens, 1.26× fewer in English.

## Narrow integers and packed arrays

\`mod bits_uN;\` and \`bits_iN;\` provide integers from 1 to 63 bits. \`mod packed_uNxM;\` packs M N-bit values without gaps. These modules are handled by the compiler; no module files are stored on disk.

Packed-array cost was measured on 2026-12-25 on one machine (median of five runs, eight million reads and writes): \`[u16; 4096]\` took 25 ms and used 8192 bytes; \`packed_u12x4096\` took 270 ms and used 6144 bytes. This saves one quarter of memory at roughly ten times the runtime. Use packed arrays only when memory is the limiting resource.

## Default rational arithmetic

The language specification and standard CLI define unsuffixed numbers as exact rational values. Before compilation, the Rust CLI appends `lib/fraction.anu` as the internal `__anu_default_fraction` module; the Anu compiler lowers literals, arithmetic, comparisons, and printing to that module. Explicitly typed and suffixed integers retain fixed-width integer behavior. Fraction magnitudes use dynamically growing base-4096 `u12` limbs with no fixed bit-width ceiling. A `Big` uses inline storage when its capacity is at most four limbs; larger buffers use the heap. Heap buffers, including intermediate values, are not reclaimed until process exit, so repeated arithmetic on sufficiently large values can exhaust a configured data limit. Exact arithmetic uses no floating point and stops on division by zero. On Linux x86-64, the allocator checks whether the kernel granted a requested `brk` increase and stops if it did not. `ANU_RUN_MEMORY_LIMIT_BYTES` optionally lowers the generated program's Linux `RLIMIT_DATA` soft limit for `anu run`; tests check a successful small rational computation under 16 MiB, 200,000 exact additions of `0.1` producing `200001/10` under 256 KiB, and status 101 with `panicked: assertion failed` when a 1-byte limit denies heap growth. `ANU_COMPILE_MEMORY_LIMIT_BYTES` optionally lowers the self-hosted compiler process's `RLIMIT_AS` for `anu check`, `anu build`, and `anu run`; this limits virtual address space, not physical RAM. A regression checks success under 256 MiB and refusal under 1 byte. Both settings are unset by default and do not limit total resident memory, the Rust CLI host, source preparation, Cargo/build-script memory, or direct execution of a built file. General OOM, overcommit, and OOM termination remain operating-system behavior. The CLI still limits each source file to 262144 bytes; this limits literal input length, not the size of values computed at run time. A standalone bootstrap compiler does not inject the module by itself.

## Admission rule (W0 profile, `3)

A construct is admitted only when its behavior can be fully defined briefly, no second construct is needed for the same task, its lowering is visible, and its rules can be checked.

## Examples

| Topic | Example |
|---|---|
| Constants, \`let\`, and \`u64::from\` conversions | [01](../tests/core/01-variables.anu) |
| Functions, \`&mut\`, and \`return\` | [02](../tests/core/02-procedures.anu) |
| \`if\` and \`while\` | [03](../tests/core/03-control.anu) |
| Structs | [04](../tests/core/04-structs.anu) |
| Fixed-length arrays | [05](../tests/core/05-arrays.anu) |
| Modules | [06](../tests/core/06-modules.anu) |
| Function parameters | [07](../tests/core/07-fn-parameter.anu) |
| Input and text output through [../language/system.anu](../language/system.anu) | [08](../tests/core/08-reader.anu) |
| Numbers from input and arrays in structs | [10](../tests/core/10-stack-and-numbers.anu) |

## Features removed on 2026-12-23

The core removed \`for\` (use \`while\`), a trailing expression as a function result (use \`return\`), bitwise operations and shifts, assignment operators other than \`=\`, \`+=\`, and \`-=\`, and shorthand struct-field initialization. \`u64::from(x)\` was added instead of \`as\`, which silently truncates numbers.

## Testing

Run the required Anu compiler tests natively on Windows:

\`\`\`powershell
cargo test
\`\`\`

Run a supported program (native Linux x86-64 or Windows x86-64):

\`\`\`powershell
anu run tests/core/03-control.anu
\`\`\`

Warning: `anu run` executes generated native code with the caller's operating-system permissions. It does not sandbox programs or isolate resources. Do not treat untrusted programs as isolated.

On native Linux x86-64, set `ANU_COMPILE_TIMEOUT_MS` to a positive integer number of milliseconds to limit the self-hosted compiler process used by `anu check`, `anu build`, and `anu run`. If it expires, the compiler is killed, the CLI writes `compilation timed out after <milliseconds> ms`, and the command fails. `ANU_COMPILE_MEMORY_LIMIT_BYTES` optionally lowers that compiler process's `RLIMIT_AS` soft limit; it must be a positive integer number of bytes and is unset by default. Tests check successful compilation under 256 MiB and failure under 1 byte. This limits virtual address space, not physical RAM, and does not limit the Rust CLI host or source preparation. Neither compilation setting limits Cargo/build-script resources. Set `ANU_RUN_TIMEOUT_MS` to a positive integer number of milliseconds to limit only the generated program's wall-clock run time under `anu run`; on expiry, the CLI kills that process, writes `execution timed out after <milliseconds> ms`, and exits with status 124. `ANU_RUN_MEMORY_LIMIT_BYTES` optionally lowers the generated program's Linux data-segment limit, including its `brk` heap; `ANU_RUN_STACK_LIMIT_BYTES` optionally lowers its `RLIMIT_STACK` limit. Each setting must be a positive integer number of bytes and is unset by default. Linux x86-64 tests check that a small rational program succeeds with a 16 MiB data limit and that denied heap growth under a 1-byte data limit exits with status 101 and `panicked: assertion failed`; a simple program succeeds with an 8 MiB stack limit, while recursion fails with a 64 KiB stack limit. The stack signal and diagnostic remain operating-system behavior. These run limits apply only to the generated child launched by `anu run`, not direct execution of a built file or Windows/WSL. `RLIMIT_DATA` does not bound stack or all mapped memory, and `RLIMIT_STACK` does not bound total resident memory or aggregate child processes. General OOM, overcommit, and OS termination behavior remain controlled by the operating system.

The Rust integration tests cover the CLI, a supported integer program, the
documented stdin buffer, default rational values, process arguments, and
power-of-two integer arithmetic on Windows. Linux adds seed-bootstrap and
resource-limit tests for recursion and rational arithmetic. The self-hosting
tests check reproducibility. The repository no longer contains Python programs;
the maintained build and test path uses Rust.

## Compiler confidence

Windows CI compares 18 shared runtime programs between the Anu CLI, self-hosted
generation 7, `rustc`, and Rattle-Wins-11. It also checks 24 generated grammar
templates and one-token mutations with the Anu CLI, generation 7, the Anu core
checker, `rustc`, and Rattle-Wins-11. The comparison builds generations 1–7 and
requires byte identity before using generation 7. Rattle-Wins-11 uses
`--unproved`; these comparisons do not discharge proof obligations. The formal
Rattle proof corpus is retained separately and is not part of required Windows
CI. These bounded checks cover selected behavior; they do not prove the Anu compiler.
The former Python fuzzers have partial, bounded Anu replacements; unrestricted
fuzzing and the historical test-runner measurements are not maintained.

## Compiler

\`\`\`powershell
anu build tests/core/03-control.anu control
\`\`\`

[../language/compiler.anu](../language/compiler.anu) is the Anu compiler written in Anu. On Linux x86-64 it emits an ELF executable; on Windows x86-64 the Rust-hosted fallback emits a PE32+ executable. Both formats contain x86-64 machine code and need no C, assembly source, or external linker.

On native Linux x86-64, `build.rs` starts from the checked-in `generated/anu-seed-linux-x86_64` executable and builds the Anu compiler through generations 1–7. The build requires generations 1–7 to be byte-for-byte identical, then requires generation 7 to compile and run control-flow, rational-arithmetic, and AVX2 array-fill programs. For repeated `i32` array initialization with at least eight elements, generated programs check CPU and OS AVX2 state at runtime and use a scalar fallback when the checks fail. The Linux CLI embeds generation 7 and uses it to compile programs. Windows CI separately checks seven byte-identical PE generations after the Rust-hosted bootstrap; generation 7 must compile and run control-flow, array, AVX2-fill, and rational smoke programs. On Windows x86-64, generated programs use Windows console APIs for input/output and the process heap. Windows programs support `system::argument_count` and `system::argument_byte`; the latter converts command-line arguments from UTF-16 to UTF-8 and returns one byte at a time. Other cross-targets use the Rust fallback but are not claimed as supported. These checks verify reproducible self-hosting and selected execution paths, not full compiler correctness. See [Generation 6](GENERATION-6.md) for the CPU gate and performance limits.

The standard CLI provides these numeric forms by adding the fraction module before compilation:

- Unsuffixed integers and decimals are exact rational values. They support \`+ - * /\`, comparisons, and \`println!\`; denominator normalization is exact. Magnitudes grow dynamically until available process memory is exhausted.
- Explicit integer types and suffixes select fixed-width integer operations. Integer overflow and division by zero stop the program. Negation is supported for signed numbers. \`T::from\` only converts to a wider type.
- \`const\`, \`let\` with an explicit type or a type inferred from a constant or variable, \`while\`, \`if\` / \`else if\`, \`assert!\`, \`println!\`, and the \`system\` module.
- \`struct\` values (with \`derive(Clone, Copy)\` for copying), value parameters and return values, arrays with bounds checks and array literals \`[a, b, c]\`. Local arrays are copied when their elements implement \`Copy\`; an array held in a variable can be moved even without \`Copy\`. Copies also work for nested arrays. Supported results include returned arrays (\`return [v; N]\`, \`return [a, b]\`, \`return place\`, nested array literals, and \`let a = function();\`), nested structs (struct fields, \`b.a.x\`, and nested literals), arrays of structs (\`[S { .. }, S { .. }]\`), and arrays of arrays (\`[[T; M]; N]\`).
- \`fn\` with \`&\` and \`&mut\`. Numeric references in parameters (\`&u32\`, \`&u8\`) can be read through \`*x\` and passed onward. An \`&mut\` reference can be passed as \`&\`; writes through \`&\` and passing \`&\` where \`&mut\` is required are rejected. Function parameters can themselves be functions: \`fn(..) -> ..\`.
- Inline and file-based \`mod\`, \`pub\`, \`use\`, narrow integers, and packed arrays.

The current compiler and test suite do not include the former Python-based
differential and fuzz tools.

Type checking is partial. Detected type mismatches report the expected and actual type names with a source line and byte column; the compiler does not yet diagnose every type or borrow error specifically. For struct literals, it checks each field's type and visibility and detects missing or duplicate fields. Anu does not detect stack exhaustion or define its diagnostic; the operating system controls the process stack limit and termination. Linux-specific resource-limit fixtures remain platform-specific and are not run by the required Windows test workflow. They check recursion and memory behavior under Linux `RLIMIT` settings; they do not require a particular signal or OS diagnostic.

A concise list of guarantees and limits is in [GUARANTEES.md](GUARANTEES.md).

## Proofs

The verification guide records Rattle contracts and their limits. The Windows
Rattle kit used by required CI is a runtime port that requires `--unproved`, so
the Windows workflow does not run theorem checks. The formal proof corpus and
Linux/Bazel runner remain separate research tools, not required CI checks.
Historical cases without Bazel targets are not automated. Proven contracts cover
selected functions, not the Anu compiler.

“Proved” means the program's functions were proved. \`fn main\` is not included in the crate, so its calls are not verified. At runtime, the functions' own \`assert!\` statements still guard those calls.

## Checker history

\`09-checker.anu\` is a checker example written in Anu. A former Python reference
checker was compared with this example on 6,032 programs on 2026-12-23, with no
differences in verdicts or line numbers. That result is historical evidence,
not a proof; the Python checker and comparison helper have been removed, and the
current Rust test suite does not reproduce that comparison.

The Rust CLI supplies the default fraction module and uses the self-hosted
compiler on native Linux x86-64. The bootstrap compiler used directly does not
add the module.
