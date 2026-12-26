# Language sources

[Ukrainian version](README.uk.md)

- `compiler.anu` is the self-hosted compiler source consumed by the root Cargo `build.rs`.
- `system.anu` is the built-in system module appended by the build script.
- `grammar.ebnf` is the formal grammar read by the reference checker.

These are language sources, not Rust crate files. The Rust entry point remains in the conventional `src/main.rs` location.