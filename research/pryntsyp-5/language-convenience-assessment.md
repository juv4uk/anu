# Language Convenience Assessment for CML

*Generated on December 25, 2026*

## Overview

This assessment evaluates the convenience of the CML (CML = "CML" or "Compiled My-Lisp") language for day-to-day development work, based on codebase exploration conducted December 25, 2026.

## Strengths (What Works Well)

### 1. Lisp-like S-expression Syntax
- Consistent and predictable syntax
- Easy to parse and manipulate programmatically
- Context-sensitive apostrophe (quote vs. symbol character) supports multilingual identifiers
- Ukrainian/Cyrillic symbols natively supported: `об'єкт`, `зв'язок`, `п'ять`

### 2. Exact Semantics Without Surprises
- **Integers**: Exact `i64`, no floating-point issues
- **Rationals**: Exact `n/d` (gcd-reduced at parse time)
- **Overflow**: Stops program (not silent wrapping)
- **Division by zero**: Stops program
- **Out-of-bounds**: Stops program

### 3. Multi-Backend Support From One IR
- FPGA assembly via `compiler.rs`
- C emitter via `c_backend.rs`
- x86-64 freestanding backend
- WASI preview-1 target
- IR (`ir.rs`) is truly backend-neutral

### 4. Tooling Support
- `cml compile` CLI works
- Conformance test pipeline is "blind" (one pipeline fits all 35 tier-1 fixtures)
- Good error messages with line/column info
- `parser::parse` returns structured `ParseError`

### 5. deliberate Language Design Choices
- `defmacro` is compile-time only - never reaches the FPGA compiler
- `equal?` is a native FPGA subroutine (worklist-based, no CALL/RET recursion)
- Macros differentially tested against my-lisp CLI
- Ukrainian symbol support built-in
- No floats (exact rationals only, per SENS Contract 12.0)
- Context-sensitive reader: leading `'` = quote, `'` inside identifier = ordinary character

## Convenience Challenges

### 1. Ecosystem Dependencies
- Requires `my-lisp` sibling repo for semantic oracle (eval/parse/diagnose)
- Requires `fpga-lisp` for assembler and ISA contract (`isa-contract.lisp`, current version 1.4)
- `iverilog` + `python3` needed for FPGA simulation via `vvp`
- CI provides fresh checkouts on every push; local setup may need all tools

### 2. Target Limitations
- fpga-lisp: max 8 call arguments (R1..R3, R5..R9)
- Rationals and strings have some C-backend limitations
- `#f32` numeric buffers unsupported at front-end admission

### 3. Complex Contract Versioning
- Multi-channel system: `build-source`, `supported-pin`, `observed-current`
- Current status: `compatibility.lisp` records `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `status=upgrade-required`
- Upgrading global contract requires per-backend parity

### 4. Learning Curve
- Lisp syntax + domain-specific contracts + SENS integration
- Multiple interacting systems (parser, macro expander, lowerer, compiler, backends)
- SENS DomainIdentity vs. historical Sid8/Sens8 distinctions

## Productivity Flow

```
parse → macro-expand → lower → compile → assemble → simulate → decode → compare
```

The conformance test pipeline is well-designed: one fixed adapter runs unmodified against all tier-1 fixtures. Differential testing against the my-lisp CLI catches bugs early.

## Rating: 7/10 for Convenience

**Pros**: Exact semantics prevent entire classes of bugs; multi-backend IR means write-once-many-targets; good error messages; differential testing catches regressions; Ukrainian symbol support.

**Cons**: Ecosystem setup requires multiple repos/tools; 8-argument limit on fpga-lisp; complex contract versioning; Lisp syntax may be unfamiliar; rationals/strings have some backend limitations.

**Bottom line**: The language is **convenient for systems programming with verified semantics**. Once the ecosystem is configured, the edit-compile-verify cycle is smooth, especially for pure computation, list processing, and recursive definitions. The deliberate design choices (exact math, no floats, context-sensitive reader) pay off in reliability, even if they add initial complexity.

## Key Files for Quickstart

| Purpose | File |
|---|---|
| Language contract & compatibility | `compatibility.lisp` |
| Parser with apostrophe handling | `src/parser.rs` |
| Macro expansion (defmacro) | `src/macros.rs` |
| IR lowering | `src/lower.rs` |
| FPGA compiler | `src/compiler.rs` |
| C backend | `src/c_backend.rs` |
| Conformance test adapter | `tests/conformance_test.rs` |
| Example: identity lambda | `examples/nucleus_witness_lambda.rs` |
| Example: nucleus witness | `examples/nucleus_witness.rs` |