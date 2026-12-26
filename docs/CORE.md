<!-- SPDX-License-Identifier: LicenseRef-VOLNOSTI -->

# Anu: Wirth-style small core

[Ukrainian version](CORE.uk.md)

## Documentation language

English is the primary language for Anu project documentation and AI-agent work. The language reference is [reference/language.md](reference/language.md), with its complete Ukrainian counterpart at [reference/language.uk.md](reference/language.uk.md). New and substantially revised technical documents and tasks must provide English first and Ukrainian second.

This communication policy does not define or change the Anu programming-language syntax or alphabet. It does not permit Ukrainian transliteration or Latinized Anu syntax. Such changes require the owner's explicit decision. See the [repository language policy](LANGUAGE-POLICY.md).

## Project

The name is Sanskrit अणु, meaning the smallest thing or atom (and sounding like “A nu!”). The command-line entry point is the Rust binary \`anu\`.

Anu uses a small Rust-like syntax, but its default numeric semantics are exact rational values and differ from Rust. This report and its grammar define the language, not an individual compiler ([ADR-007](decisions/2026-12-23-rattle-core-subset.md)). The project began from the “Rattle Core” direction in AHAPXICT's research in ecosystem.

Status: draft.

- **Meaning of each construct:** [reference/language.md](reference/language.md).
- **Syntax:** [../language/grammar.ebnf](../language/grammar.ebnf). The reference checker reads this exact file, so the grammar and checker cannot silently diverge.

## Self-description

The Rust command-line program provides \`help\`, \`check\`, \`build\`, and \`run\`. The grammar and language reference are maintained in separate files.

\`\`\`powershell
anu help
\`\`\`

Check a program without running it with \`anu check program.anu\`. A rejection shows the source line and a caret at the offending column. Exit code 0 means success; nonzero means the compiler rejected the program or could not complete the command.

The Rust compiler reports diagnostics in English. Python reference tools are optional development utilities; they are not called by the compiler executable or by \`cargo test\`.

### Token cost of diagnostic language

Measured on 2026-12-24 with [../tools/tokens.py](../tools/tokens.py) and the Qwen2.5-Coder tokenizer. Claude uses a different tokenizer, so its counts may differ.

| Item | Ukrainian | English | Difference |
|---|---:|---:|---:|
| All hints | 848 | 569 | 1.49× |
| 29 full rejection messages | 1773 | 1271 | 1.39× |
| Code without comments: transliterated names vs English names | 11836 | 10739 | 1.10× |

English diagnostics contain slightly more characters. The extra token cost comes from Cyrillic. The complete description (\`--describe\`, including grammar, library, and examples) used 7523 Ukrainian tokens and 5950 English tokens, 1.26× fewer in English.

## Narrow integers and packed arrays

\`mod bits_uN;\` and \`bits_iN;\` provide integers from 1 to 63 bits. \`mod packed_uNxM;\` packs M N-bit values without gaps. These modules are generated in memory by \`tools/core_check.py\`; no module files are stored on disk.

Packed-array cost was measured on 2026-12-25 on one machine (median of five runs, eight million reads and writes): \`[u16; 4096]\` took 25 ms and used 8192 bytes; \`packed_u12x4096\` took 270 ms and used 6144 bytes. This saves one quarter of memory at roughly ten times the runtime. Use packed arrays only when memory is the limiting resource.

## Default rational arithmetic

The language specification defines unsuffixed numbers as exact rational values. The current Rust compiler does not implement that behavior and refuses default rational values; it supports its documented integer subset. The former Python runtime has been removed. Rational arithmetic must not be described as supported until the Rust compiler and its tests implement it.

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

Run the Rust compiler tests on Windows or Linux:

\`\`\`powershell
cargo test
\`\`\`

Run a supported program (Linux or WSL):

\`\`\`powershell
anu run tests/core/03-control.anu
\`\`\`

The Rust integration tests cover the CLI, a supported integer program,
self-building the compiler source, and rejection of default rational values. A
runtime smoke test runs on Linux. These tests do not require Python. Optional
research and proof tools under \`tools/\` are still Python programs and are not
part of \`cargo test\`.

## Compiler confidence

[../tools/fuzz.py](../tools/fuzz.py) generates random programs and independently computes in Python what they must print and where they must stop. Coverage includes integer types, \`+ - * / %\`, comparisons, \`if\`, \`while\`, arrays, \`from\`, function calls, structs and copies, \`&mut\` borrows, and \`assert!\`. Modules, recursion, and text are not covered by this fuzzer.

\`\`\`powershell
env CORE_COMPILER=rattle python3 tools/fuzz.py 300 1
\`\`\`

Earlier test-runner timing measurements are historical and do not describe the current Rust test suite.

## Compiler

\`\`\`powershell
anu build tests/core/03-control.anu control
\`\`\`

[../language/compiler.anu](../language/compiler.anu) is the Anu compiler written in Anu. It reads a program and emits a complete Linux x86-64 executable: an ELF header and machine instructions, without C, assembly source, or a linker.

The compiler source is written in Anu and the Rust bootstrap builds it. Current integration tests verify that it can compile its own source into a Linux ELF executable; they do not check byte-for-byte self-hosting parity.

The self-hosted compiler builds its supported integer examples and programs in \`research/\`; it rejects default rational examples until its code generator supports them:

- Integer types \`u8\`, \`u16\`, \`u32\`, \`u64\`, \`usize\`, \`i8\`, \`i16\`, \`i32\`, \`i64\`, and \`bool\`. Overflow and division by zero stop the program. Negation is supported for signed numbers. \`T::from\` only converts to a wider type.
- \`const\`, \`let\` with an explicit type or a type inferred from a constant or variable, \`while\`, \`if\` / \`else if\`, \`assert!\`, \`println!\`, and the \`system\` module.
- \`struct\` values (with \`derive(Clone, Copy)\` for copying), value parameters and return values, arrays with bounds checks and array literals \`[a, b, c]\`. Local arrays are copied when their elements implement \`Copy\`; an array held in a variable can be moved even without \`Copy\`. Copies also work for nested arrays. Supported results include returned arrays (\`return [v; N]\`, \`return [a, b]\`, \`return place\`, nested array literals, and \`let a = function();\`), nested structs (struct fields, \`b.a.x\`, and nested literals), arrays of structs (\`[S { .. }, S { .. }]\`), and arrays of arrays (\`[[T; M]; N]\`).
- \`fn\` with \`&\` and \`&mut\`. Numeric references in parameters (\`&u32\`, \`&u8\`) can be read through \`*x\` and passed onward. An \`&mut\` reference can be passed as \`&\`; writes through \`&\` and passing \`&\` where \`&mut\` is required are rejected. Function parameters can themselves be functions: \`fn(..) -> ..\`.
- Inline and file-based \`mod\`, \`pub\`, \`use\`, narrow integers, and packed arrays.

Optional differential and fuzz tools under \`tools/\` compare selected integer programs with Rust or independently compute expected results. These scripts require Python when used; they are not part of the runtime or the standard \`cargo test\` suite.

Type checking is partial. For struct literals, the compiler checks each field's type and visibility and detects missing or duplicate fields. The program does not detect stack overflow from excessive recursion; the Linux kernel stops it.

A concise list of guarantees and limits is in [GUARANTEES.md](GUARANTEES.md).

## Proofs

[../tools/prove.py](../tools/prove.py) translates a core program for Rattle. Leading \`assert!\` statements become requirements on callers; \`assert!\` statements before the final \`return name;\` become postconditions that callers may use. Examples and limitations are in [the verification guide](../tests/verification/README.md). This runs in CI on Linux.

“Proved” means the program's functions were proved. \`fn main\` is not included in the crate, so its calls are not verified. At runtime, the functions' own \`assert!\` statements still guard those calls.

## Two checkers

[../tools/core_check.py](../tools/core_check.py) is an optional Python reference checker and reads the grammar from a file. [09-checker.anu](../tests/core/09-checker.anu) is a checker example written in Anu. On 2026-12-23, [../tools/verify.py](../tools/verify.py) compared them on 6032 programs, including 3000 random programs generated from the grammar. There were zero differences in verdicts or line numbers. This is historical evidence for those inputs, not a proof, and these tools are not invoked by the Rust compiler or \`cargo test\`.

The reference and Anu checker examples have historically used matching replacement advice. The Rust integration suite does not currently test that comparison.

The core checker knows the same rejections and hints as the reference checker: Rust-specific patterns (\`habit()\`: bitwise operations with an exact shift replacement, hexadecimal numbers, slices, \`if\` as a value, \`let\` without a value, generics, an empty \`println!()\`, struct fields without values, and tuples), \`!\` before a number, and misplaced \`///\` or \`//!\` comments. It does not yet know Rust reserved words (\`try\`, \`gen\`, \`final\`, \`yield\`), \`f32\`/\`f64\`, \`u32::MAX\` and similar constants, narrow-integer module names such as \`bits_u12\`, or braces in \`println!\` strings.

**Limits:** the current Rust CLI uses the self-hosted compiler and rejects default rational values. The Python reference checker and related helpers are optional research tools, not runtime components.
