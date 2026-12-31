# Language sources

[Ukrainian version](README.uk.md)

- `compiler.anu` is the self-hosted compiler source consumed by the root Cargo `build.rs`.
- `characters.anu` is the lowest part of the compiler: what each byte of a program is. The compiler is built in layers: a line `mod name;` of `compiler.anu` brings in `name.anu`, and a part uses only parts named before it.
- `state.anu` is the state of the compiler, and `bytes.anu` writes the bytes of the program on it.
- `scanner.anu` splits the text of a program into tokens and answers questions about them.
- `types.anu` is the kinds of values; `diagnostics.anu` is what the compiler says when it refuses a program.
- `machine.anu` is single processor instructions; `windows.anu` is what a Windows program needs; `cuda.anu` is the tables for the graphics card.
- `names.anu` finds what a name stands for; `literals.anu` reads constants; `cuda_host.anu` runs the graphics card from the processor; `kernel.anu` translates a function into the language of the card.
- `imports.anu` is the modules of a program; `runtime.anu` is the fixed part of every program; `values.anu`, `intrinsics.anu`, `expressions.anu`, `statements.anu` and `toplevel.anu` compile the program itself, each on top of those before it.
- `system.anu` is the built-in system module appended by the build script.
- `grammar.ebnf` is the formal grammar for the shared Rattle core, read by the reference checker; it is not a complete grammar for every Anu compiler form.

These are language sources, not Rust crate files. The Rust entry point remains in the conventional `src/main.rs` location.